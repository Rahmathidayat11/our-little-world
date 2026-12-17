//! Tanggal penting — setara `server-python/app/api/important_dates.py`.

use axum::extract::Path;
use axum::response::IntoResponse;
use axum::routing::{delete, get, post, put};
use axum::{Extension, Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::api::ts;
use crate::db;
use crate::dates::validate_iso_date;
use crate::error::{AppError, ApiResult};
use crate::jwt::{couple_of, CurrentUser};
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/{date_id}", get(get_one).put(update).delete(remove))
}

fn not_found() -> AppError {
    AppError::not_found("Tanggal tidak ditemukan.")
}

#[derive(Deserialize)]
struct DatePayload {
    title: Option<String>,
    date: Option<String>,
    type_: Option<String>,
    #[serde(rename = "type")]
    type_alias: Option<String>,
    recurring: Option<serde_json::Value>,
    note: Option<String>,
}

fn row_to_item(r: &sqlx::postgres::PgRow) -> ApiResult<Value> {
    use sqlx::Row;
    Ok(json!({
        "id": r.try_get::<i64, _>("id")?,
        "couple_id": r.try_get::<i64, _>("couple_id")?,
        "user_id": r.try_get::<i64, _>("user_id")?,
        "title": r.try_get::<String, _>("title")?,
        "date": r.try_get::<String, _>("date")?,
        "type": r.try_get::<String, _>("type")?,
        "recurring": r.try_get::<i32, _>("recurring")?,
        "note": r.try_get::<Option<String>, _>("note")?,
        "created_at": ts(r.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at")?),
    }))
}

fn as_flag(value: &Option<serde_json::Value>, existing: i32) -> i32 {
    match value {
        Some(serde_json::Value::Bool(b)) => {
            if *b {
                1
            } else {
                0
            }
        }
        Some(serde_json::Value::Number(n)) => {
            if n.as_i64().unwrap_or(0) != 0 {
                1
            } else {
                0
            }
        }
        _ => existing,
    }
}

async fn list(
    Extension(user): Extension<CurrentUser>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;
    let rows = sqlx::query(
        "SELECT d.id, d.couple_id, d.user_id, d.title, d.date, d.type, d.recurring, d.note, \
                d.created_at, u.display_name AS author_name \
         FROM important_dates d JOIN users u ON u.id = d.user_id \
         WHERE d.couple_id = $1 \
         ORDER BY d.date ASC",
    )
    .bind(couple_id)
    .fetch_all(pool)
    .await
    ?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        use sqlx::Row;
        let mut item = row_to_item(&r)?;
        if let Value::Object(map) = &mut item {
            map.insert("author_name".into(), json!(r.try_get::<String, _>("author_name").unwrap_or_default()));
        }
        out.push(item);
    }
    Ok(Json(json!(out)))
}

async fn get_one(
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;
    let row = sqlx::query(
        "SELECT id, couple_id, user_id, title, date, type, recurring, note, created_at \
         FROM important_dates WHERE id = $1 AND couple_id = $2",
    )
    .bind(id)
    .bind(couple_id)
    .fetch_optional(pool)
    .await
    ?
    .ok_or_else(not_found)?;
    Ok(Json(row_to_item(&row)?))
}

async fn create(
    Extension(user): Extension<CurrentUser>,
    Json(payload): Json<DatePayload>,
) -> Result<impl IntoResponse, AppError> {
    let couple_id = couple_of(&user)?;

    let title = payload.title.as_deref().unwrap_or("").trim();
    if title.is_empty() {
        return Err(AppError::validation("Judul wajib diisi."));
    }
    if title.chars().count() > 200 {
        return Err(AppError::validation("Judul terlalu panjang."));
    }
    let date = payload.date.as_deref().unwrap_or("").trim();
    let date = validate_iso_date(date).ok_or_else(|| AppError::validation("Tanggal harus berupa tanggal yang valid (YYYY-MM-DD)."))?;

    let type_ = match payload.type_alias.as_deref().or(payload.type_.as_deref()) {
        Some(t) if !t.trim().is_empty() => t.trim().to_string(),
        _ => "lainnya".to_string(),
    };
    if type_.chars().count() > 200 {
        return Err(AppError::validation("Jenis terlalu panjang."));
    }
    let recurring = as_flag(&payload.recurring, 1);
    let note = payload.note.as_deref().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    if let Some(ref n) = note {
        if n.chars().count() > 20_000 {
            return Err(AppError::validation("Catatan terlalu panjang."));
        }
    }

    let pool = db::get_pool().await?;
    let row = sqlx::query(
        "INSERT INTO important_dates (couple_id, user_id, title, date, type, recurring, note) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         RETURNING id, couple_id, user_id, title, date, type, recurring, note, created_at",
    )
    .bind(couple_id)
    .bind(user.id)
    .bind(title.to_string())
    .bind(date)
    .bind(type_)
    .bind(recurring)
    .bind(note)
    .fetch_one(pool)
    .await
    ?;

    Ok((axum::http::StatusCode::CREATED, Json(row_to_item(&row)?)))
}

async fn update(
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(payload): Json<DatePayload>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;

    let existing = sqlx::query_as::<_, (String, String, String, i32, Option<String>)>(
        "SELECT title, date, type, recurring, note FROM important_dates WHERE id = $1 AND couple_id = $2",
    )
    .bind(id)
    .bind(couple_id)
    .fetch_optional(pool)
    .await
    ?
    .ok_or_else(not_found)?;
    let (old_title, old_date, old_type, old_recurring, old_note) = existing;

    let title = match payload.title.as_deref() {
        Some(t) if !t.trim().is_empty() => t.trim().to_string(),
        _ => old_title,
    };
    if title.chars().count() > 200 {
        return Err(AppError::validation("Judul terlalu panjang."));
    }
    let date = match payload.date.as_deref() {
        Some(d) if !d.trim().is_empty() => {
            validate_iso_date(d).ok_or_else(|| AppError::validation("Tanggal harus berupa tanggal yang valid (YYYY-MM-DD)."))?
        }
        _ => old_date,
    };
    let type_ = match payload.type_alias.as_deref().or(payload.type_.as_deref()) {
        Some(t) if !t.trim().is_empty() => t.trim().to_string(),
        _ => old_type,
    };
    if type_.chars().count() > 200 {
        return Err(AppError::validation("Jenis terlalu panjang."));
    }
    let recurring = as_flag(&payload.recurring, old_recurring);
    let note = match payload.note.as_deref() {
        Some(n) if !n.trim().is_empty() => Some(n.trim().to_string()),
        _ => old_note,
    };
    if let Some(ref n) = note {
        if n.chars().count() > 20_000 {
            return Err(AppError::validation("Catatan terlalu panjang."));
        }
    }

    let row = sqlx::query(
        "UPDATE important_dates SET title = $3, date = $4, type = $5, recurring = $6, note = $7 \
         WHERE id = $1 AND couple_id = $2 \
         RETURNING id, couple_id, user_id, title, date, type, recurring, note, created_at",
    )
    .bind(id)
    .bind(couple_id)
    .bind(title)
    .bind(date)
    .bind(type_)
    .bind(recurring)
    .bind(note)
    .fetch_one(pool)
    .await
    ?;

    Ok(Json(row_to_item(&row)?))
}

async fn remove(
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;
    let result = sqlx::query("DELETE FROM important_dates WHERE id = $1 AND couple_id = $2")
        .bind(id)
        .bind(couple_id)
        .execute(pool)
        .await
        ?;
    if result.rows_affected() == 0 {
        return Err(not_found());
    }
    Ok(Json(json!({ "message": "Tanggal dihapus." })))
}

//! Kejutan — setara `server-python/app/api/surprises.py` (logika reveal).

use axum::extract::Path;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Extension, Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::api::ts;
use crate::db;
use crate::dates::{today_iso, validate_iso_date};
use crate::error::{AppError, ApiResult};
use crate::jwt::{couple_of, CurrentUser};
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/:surprise_id", get(get_one).put(update).delete(remove))
}

fn not_found() -> AppError {
    AppError::not_found("Kejutan tidak ditemukan.")
}

#[derive(Deserialize)]
struct SurprisePayload {
    title: Option<String>,
    content: Option<String>,
    reveal_date: Option<String>,
}

fn row_to_item(r: &sqlx::postgres::PgRow) -> ApiResult<Value> {
    use sqlx::Row;
    Ok(json!({
        "id": r.try_get::<i64, _>("id")?,
        "couple_id": r.try_get::<i64, _>("couple_id")?,
        "user_id": r.try_get::<i64, _>("user_id")?,
        "title": r.try_get::<String, _>("title")?,
        "content": r.try_get::<String, _>("content")?,
        "reveal_date": r.try_get::<String, _>("reveal_date")?,
        "created_at": ts(r.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at")?),
    }))
}

/// Samakan kontrak `list`/`get_one`/`update`: isi kejutan yang belum waktunya
/// tidak boleh keluar lewat endpoint mana pun.
fn mask_if_locked(item: &mut Value, reveal_date: &str, today: &str) -> bool {
    let revealed = reveal_date <= today;
    if let Value::Object(map) = item {
        map.insert("revealed".into(), json!(revealed));
        if !revealed {
            map.insert("content".into(), Value::Null);
        }
    }
    revealed
}

async fn list(
    Extension(user): Extension<CurrentUser>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let today = today_iso();
    let pool = db::get_pool().await?;
    let rows = sqlx::query(
        "SELECT s.id, s.couple_id, s.user_id, s.title, s.content, s.reveal_date, s.created_at, \
                u.display_name AS author_name \
         FROM surprises s JOIN users u ON u.id = s.user_id \
         WHERE s.couple_id = $1 \
         ORDER BY s.reveal_date ASC",
    )
    .bind(couple_id)
    .fetch_all(pool)
    .await
    ?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        use sqlx::Row;
        let reveal_date = r.try_get::<String, _>("reveal_date").unwrap_or_default();
        let mut item = row_to_item(&r)?;
        if let Value::Object(map) = &mut item {
            map.insert("author_name".into(), json!(r.try_get::<String, _>("author_name").unwrap_or_default()));
        }
        mask_if_locked(&mut item, &reveal_date, &today);
        out.push(item);
    }
    Ok(Json(json!(out)))
}

async fn get_one(
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let today = today_iso();
    let pool = db::get_pool().await?;
    let row = sqlx::query(
        "SELECT id, couple_id, user_id, title, content, reveal_date, created_at \
         FROM surprises WHERE id = $1 AND couple_id = $2",
    )
    .bind(id)
    .bind(couple_id)
    .fetch_optional(pool)
    .await
    ?
    .ok_or_else(not_found)?;
    let reveal_date = {
        use sqlx::Row;
        row.try_get::<String, _>("reveal_date").unwrap_or_default()
    };
    let mut item = row_to_item(&row)?;
    mask_if_locked(&mut item, &reveal_date, &today);
    Ok(Json(item))
}

async fn create(
    Extension(user): Extension<CurrentUser>,
    Json(payload): Json<SurprisePayload>,
) -> Result<impl IntoResponse, AppError> {
    let couple_id = couple_of(&user)?;

    let title = payload.title.as_deref().unwrap_or("").trim();
    if title.is_empty() {
        return Err(AppError::validation("Judul wajib diisi."));
    }
    if title.chars().count() > 200 {
        return Err(AppError::validation("Judul terlalu panjang."));
    }
    let content = payload.content.as_deref().unwrap_or("").trim();
    if content.is_empty() {
        return Err(AppError::validation("Isi kejutan wajib diisi."));
    }
    if content.chars().count() > 20_000 {
        return Err(AppError::validation("Isi kejutan terlalu panjang."));
    }
    let reveal_date = validate_iso_date(payload.reveal_date.as_deref().unwrap_or(""))
        .ok_or_else(|| AppError::validation("Tanggal belum terkunci harus berupa tanggal yang valid (YYYY-MM-DD)."))?;

    let pool = db::get_pool().await?;
    let row = sqlx::query(
        "INSERT INTO surprises (couple_id, user_id, title, content, reveal_date) \
         VALUES ($1, $2, $3, $4, $5) \
         RETURNING id, couple_id, user_id, title, content, reveal_date, created_at",
    )
    .bind(couple_id)
    .bind(user.id)
    .bind(title.to_string())
    .bind(content.to_string())
    .bind(reveal_date)
    .fetch_one(pool)
    .await
    ?;

    Ok((axum::http::StatusCode::CREATED, Json(row_to_item(&row)?)))
}

async fn update(
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(payload): Json<SurprisePayload>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;

    let existing = sqlx::query_as::<_, (String, String, String)>(
        "SELECT title, content, reveal_date FROM surprises WHERE id = $1 AND couple_id = $2",
    )
    .bind(id)
    .bind(couple_id)
    .fetch_optional(pool)
    .await
    ?
    .ok_or_else(not_found)?;
    let (old_title, old_content, old_reveal) = existing;

    let title = match payload.title.as_deref() {
        Some(t) if !t.trim().is_empty() => t.trim().to_string(),
        _ => old_title,
    };
    if title.chars().count() > 200 {
        return Err(AppError::validation("Judul terlalu panjang."));
    }
    let content = match payload.content.as_deref() {
        Some(c) if !c.trim().is_empty() => c.trim().to_string(),
        _ => old_content,
    };
    if content.chars().count() > 20_000 {
        return Err(AppError::validation("Isi kejutan terlalu panjang."));
    }
    let reveal_date = match payload.reveal_date.as_deref() {
        Some(d) if !d.trim().is_empty() => {
            validate_iso_date(d).ok_or_else(|| AppError::validation("Tanggal belum terkunci harus berupa tanggal yang valid (YYYY-MM-DD)."))?
        }
        _ => old_reveal,
    };

    let row = sqlx::query(
        "UPDATE surprises SET title = $3, content = $4, reveal_date = $5 \
         WHERE id = $1 AND couple_id = $2 \
         RETURNING id, couple_id, user_id, title, content, reveal_date, created_at",
    )
    .bind(id)
    .bind(couple_id)
    .bind(title)
    .bind(content)
    .bind(reveal_date)
    .fetch_one(pool)
    .await
    ?;

    let mut item = row_to_item(&row)?;
    let today = today_iso();
    {
        use sqlx::Row;
        let rd = row.try_get::<String, _>("reveal_date").unwrap_or_default();
        mask_if_locked(&mut item, &rd, &today);
    }
    Ok(Json(item))
}

async fn remove(
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;
    let result = sqlx::query("DELETE FROM surprises WHERE id = $1 AND couple_id = $2")
        .bind(id)
        .bind(couple_id)
        .execute(pool)
        .await
        ?;
    if result.rows_affected() == 0 {
        return Err(not_found());
    }
    Ok(Json(json!({ "message": "Kejutan dihapus." })))
}

//! Aktivitas bersama — setara `server-python/app/api/activities.py`.

use axum::extract::Path;
use axum::response::IntoResponse;
use axum::routing::{delete, get, patch, post, put};
use axum::{Extension, Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::api::{now_iso_utc, opt_ts, ts};
use crate::db;
use crate::error::{AppError, ApiResult};
use crate::jwt::{couple_of, CurrentUser};
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/{activity_id}", get(get_one).put(update).delete(remove))
        .route("/{activity_id}/toggle", patch(toggle))
}

fn not_found() -> AppError {
    AppError::not_found("Aktivitas tidak ditemukan.")
}

#[derive(Deserialize)]
struct ActivityPayload {
    title: Option<String>,
    description: Option<String>,
}

fn row_to_item(r: &sqlx::postgres::PgRow, with_author: bool) -> ApiResult<Value> {
    use sqlx::Row;
    let done_at: Option<String> = r.try_get("done_at").unwrap_or(None);
    let done_by: Option<i64> = r.try_get("done_by").unwrap_or(None);
    let mut item = json!({
        "id": r.try_get::<i64, _>("id")?,
        "couple_id": r.try_get::<i64, _>("couple_id")?,
        "user_id": r.try_get::<i64, _>("user_id")?,
        "title": r.try_get::<String, _>("title")?,
        "description": r.try_get::<Option<String>, _>("description")?,
        "done": r.try_get::<i32, _>("done")?,
        "done_by": done_by,
        "done_at": done_at,
        "created_at": ts(r.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at")?),
    });
    if with_author {
        if let Value::Object(map) = &mut item {
            map.insert("author_name".into(), json!(r.try_get::<String, _>("author_name").unwrap_or_default()));
            map.insert("done_by_name".into(), json!(r.try_get::<Option<String>, _>("done_by_name").unwrap_or(None)));
        }
    }
    Ok(item)
}

async fn list(
    Extension(user): Extension<CurrentUser>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;
    let rows = sqlx::query(
        "SELECT a.id, a.couple_id, a.user_id, a.title, a.description, a.done, a.done_by, a.done_at, \
                a.created_at, \
                u.display_name AS author_name, \
                du.display_name AS done_by_name \
         FROM activities a \
         JOIN users u ON u.id = a.user_id \
         LEFT JOIN users du ON du.id = a.done_by \
         WHERE a.couple_id = $1 \
         ORDER BY a.done ASC, a.id DESC",
    )
    .bind(couple_id)
    .fetch_all(pool)
    .await
    ?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        out.push(row_to_item(&r, true)?);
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
        "SELECT id, couple_id, user_id, title, description, done, done_by, done_at, created_at \
         FROM activities WHERE id = $1 AND couple_id = $2",
    )
    .bind(id)
    .bind(couple_id)
    .fetch_optional(pool)
    .await
    ?
    .ok_or_else(not_found)?;
    Ok(Json(row_to_item(&row, false)?))
}

async fn create(
    Extension(user): Extension<CurrentUser>,
    Json(payload): Json<ActivityPayload>,
) -> Result<impl IntoResponse, AppError> {
    let couple_id = couple_of(&user)?;

    let title = payload.title.as_deref().unwrap_or("").trim();
    if title.is_empty() {
        return Err(AppError::validation("Judul wajib diisi."));
    }
    if title.chars().count() > 200 {
        return Err(AppError::validation("Judul terlalu panjang."));
    }
    let description = payload.description.as_deref().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    if let Some(ref d) = description {
        if d.chars().count() > 20_000 {
            return Err(AppError::validation("Deskripsi terlalu panjang."));
        }
    }

    let pool = db::get_pool().await?;
    let row = sqlx::query(
        "INSERT INTO activities (couple_id, user_id, title, description) \
         VALUES ($1, $2, $3, $4) \
         RETURNING id, couple_id, user_id, title, description, done, done_by, done_at, created_at",
    )
    .bind(couple_id)
    .bind(user.id)
    .bind(title.to_string())
    .bind(description)
    .fetch_one(pool)
    .await
    ?;

    Ok((axum::http::StatusCode::CREATED, Json(row_to_item(&row, false)?)))
}

async fn update(
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(payload): Json<ActivityPayload>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;

    let existing = sqlx::query_as::<_, (String, Option<String>)>(
        "SELECT title, description FROM activities WHERE id = $1 AND couple_id = $2",
    )
    .bind(id)
    .bind(couple_id)
    .fetch_optional(pool)
    .await
    ?
    .ok_or_else(not_found)?;
    let (old_title, old_desc) = existing;

    let title = match payload.title.as_deref() {
        Some(t) if !t.trim().is_empty() => t.trim().to_string(),
        _ => old_title,
    };
    if title.chars().count() > 200 {
        return Err(AppError::validation("Judul terlalu panjang."));
    }
    let description = match payload.description.as_deref() {
        Some(d) if !d.trim().is_empty() => Some(d.trim().to_string()),
        _ => old_desc,
    };
    if let Some(ref d) = description {
        if d.chars().count() > 20_000 {
            return Err(AppError::validation("Deskripsi terlalu panjang."));
        }
    }

    let row = sqlx::query(
        "UPDATE activities SET title = $3, description = $4 \
         WHERE id = $1 AND couple_id = $2 \
         RETURNING id, couple_id, user_id, title, description, done, done_by, done_at, created_at",
    )
    .bind(id)
    .bind(couple_id)
    .bind(title)
    .bind(description)
    .fetch_one(pool)
    .await
    ?;

    Ok(Json(row_to_item(&row, false)?))
}

async fn toggle(
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;

    let current: i32 = sqlx::query_scalar("SELECT done FROM activities WHERE id = $1 AND couple_id = $2")
        .bind(id)
        .bind(couple_id)
        .fetch_optional(pool)
        .await
        ?
        .ok_or_else(not_found)?;

    let next_done = if current == 0 { 1 } else { 0 };
    let (done_by, done_at): (Option<i64>, Option<String>) = if next_done == 1 {
        (Some(user.id), Some(now_iso_utc()))
    } else {
        (None, None)
    };

    let row = sqlx::query(
        "UPDATE activities SET done = $3, done_by = $4, done_at = $5 \
         WHERE id = $1 AND couple_id = $2 \
         RETURNING id, couple_id, user_id, title, description, done, done_by, done_at, created_at",
    )
    .bind(id)
    .bind(couple_id)
    .bind(next_done)
    .bind(done_by)
    .bind(done_at)
    .fetch_one(pool)
    .await
    ?;

    Ok(Json(row_to_item(&row, false)?))
}

async fn remove(
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;
    let result = sqlx::query("DELETE FROM activities WHERE id = $1 AND couple_id = $2")
        .bind(id)
        .bind(couple_id)
        .execute(pool)
        .await
        ?;
    if result.rows_affected() == 0 {
        return Err(not_found());
    }
    Ok(Json(json!({ "message": "Aktivitas dihapus." })))
}

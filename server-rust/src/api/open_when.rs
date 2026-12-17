//! Open When — setara `server-python/app/api/open_when.py`.

use axum::extract::{Path, State};
use axum::response::IntoResponse;
use axum::routing::{delete, get, post, put};
use axum::{Extension, Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::api::ts;
use crate::db;
use crate::error::{AppError, ApiResult};
use crate::jwt::{couple_of, CurrentUser};
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/{message_id}", get(get_one).put(update).delete(remove))
}

fn not_found() -> AppError {
    AppError::not_found("Pesan tidak ditemukan.")
}

#[derive(Deserialize)]
struct OpenWhenPayload {
    category: Option<String>,
    title: Option<String>,
    content: Option<String>,
}

fn row_to_item(r: &sqlx::postgres::PgRow) -> ApiResult<Value> {
    use sqlx::Row;
    Ok(json!({
        "id": r.try_get::<i64, _>("id")?,
        "couple_id": r.try_get::<i64, _>("couple_id")?,
        "user_id": r.try_get::<i64, _>("user_id")?,
        "category": r.try_get::<String, _>("category")?,
        "title": r.try_get::<String, _>("title")?,
        "content": r.try_get::<String, _>("content")?,
        "created_at": ts(r.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at")?),
    }))
}

async fn list(
    Extension(user): Extension<CurrentUser>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;
    let rows = sqlx::query(
        "SELECT o.id, o.couple_id, o.user_id, o.category, o.title, o.content, o.created_at, \
                u.display_name AS author_name \
         FROM open_when o JOIN users u ON u.id = o.user_id \
         WHERE o.couple_id = $1 \
         ORDER BY o.category ASC, o.id DESC",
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
        "SELECT id, couple_id, user_id, category, title, content, created_at \
         FROM open_when WHERE id = $1 AND couple_id = $2",
    )
    .bind(id)
    .bind(couple_id)
    .fetch_optional(pool)
    .await
    ?
    .ok_or_else(not_found)?;
    Ok(Json(row_to_item(&row)?))
}

/// Validasi teks umum (judul/kategori).
fn validate_text(value: &str, label: &str, max: usize, required: bool) -> Result<String, AppError> {
    let value = value.trim();
    if value.is_empty() {
        if required {
            return Err(AppError::validation(format!("{label} wajib diisi.")));
        }
        return Ok(String::new());
    }
    if value.chars().count() > max {
        return Err(AppError::validation(format!("{label} terlalu panjang.")));
    }
    Ok(value.to_string())
}

async fn create(
    Extension(user): Extension<CurrentUser>,
    Json(payload): Json<OpenWhenPayload>,
) -> Result<impl IntoResponse, AppError> {
    let couple_id = couple_of(&user)?;

    let category = validate_text(payload.category.as_deref().unwrap_or(""), "Kategori", 200, true)?;
    let title = validate_text(payload.title.as_deref().unwrap_or(""), "Judul", 200, true)?;
    let content = validate_text(payload.content.as_deref().unwrap_or(""), "Isi pesan", 20_000, true)?;

    let pool = db::get_pool().await?;
    let row = sqlx::query(
        "INSERT INTO open_when (couple_id, user_id, category, title, content) \
         VALUES ($1, $2, $3, $4, $5) \
         RETURNING id, couple_id, user_id, category, title, content, created_at",
    )
    .bind(couple_id)
    .bind(user.id)
    .bind(category.to_lowercase())
    .bind(title)
    .bind(content)
    .fetch_one(pool)
    .await
    ?;

    Ok((axum::http::StatusCode::CREATED, Json(row_to_item(&row)?)))
}

async fn update(
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(payload): Json<OpenWhenPayload>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;

    let existing = sqlx::query_as::<_, (String, String, String)>(
        "SELECT category, title, content FROM open_when WHERE id = $1 AND couple_id = $2",
    )
    .bind(id)
    .bind(couple_id)
    .fetch_optional(pool)
    .await
    ?
    .ok_or_else(not_found)?;
    let (old_category, old_title, old_content) = existing;

    let category = match payload.category.as_deref() {
        Some(c) if !c.trim().is_empty() => validate_text(c, "Kategori", 200, true)?,
        _ => old_category,
    };
    let title = match payload.title.as_deref() {
        Some(t) if !t.trim().is_empty() => validate_text(t, "Judul", 200, true)?,
        _ => old_title,
    };
    let content = match payload.content.as_deref() {
        Some(c) if !c.trim().is_empty() => validate_text(c, "Isi pesan", 20_000, true)?,
        _ => old_content,
    };

    let row = sqlx::query(
        "UPDATE open_when SET category = $3, title = $4, content = $5 \
         WHERE id = $1 AND couple_id = $2 \
         RETURNING id, couple_id, user_id, category, title, content, created_at",
    )
    .bind(id)
    .bind(couple_id)
    .bind(category.to_lowercase())
    .bind(title)
    .bind(content)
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
    let result = sqlx::query("DELETE FROM open_when WHERE id = $1 AND couple_id = $2")
        .bind(id)
        .bind(couple_id)
        .execute(pool)
        .await
        ?;
    if result.rows_affected() == 0 {
        return Err(not_found());
    }
    Ok(Json(json!({ "message": "Pesan dihapus." })))
}

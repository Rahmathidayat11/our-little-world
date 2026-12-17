//! Surat — setara `server-python/app/api/letters.py`.

use axum::extract::Path;
use axum::response::IntoResponse;
use axum::routing::get;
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
        .route("/:letter_id", get(get_one).put(update).delete(remove))
}

fn not_found() -> AppError {
    AppError::not_found("Surat tidak ditemukan.")
}

#[derive(Deserialize)]
struct LetterPayload {
    title: Option<String>,
    recipient: Option<String>,
    content: Option<String>,
    favorite: Option<serde_json::Value>,
}

fn row_to_item(r: &sqlx::postgres::PgRow) -> ApiResult<Value> {
    use sqlx::Row;
    Ok(json!({
        "id": r.try_get::<i64, _>("id")?,
        "couple_id": r.try_get::<i64, _>("couple_id")?,
        "user_id": r.try_get::<i64, _>("user_id")?,
        "title": r.try_get::<String, _>("title")?,
        "recipient": r.try_get::<Option<String>, _>("recipient")?,
        "content": r.try_get::<String, _>("content")?,
        "favorite": r.try_get::<i32, _>("favorite")?,
        "created_at": ts(r.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at")?),
        "updated_at": ts(r.try_get::<chrono::DateTime<chrono::Utc>, _>("updated_at")?),
    }))
}

/// `None` (field tidak dikirim) = pertahankan nilai lama, bukan reset ke 0.
fn favorite_flag(value: &Option<serde_json::Value>, existing: i32) -> i32 {
    match value {
        Some(serde_json::Value::Bool(b)) => i32::from(*b),
        Some(serde_json::Value::Number(n)) => i32::from(n.as_i64().unwrap_or(0) != 0),
        Some(serde_json::Value::String(s)) => {
            let s = s.trim();
            i32::from(s == "1" || s.eq_ignore_ascii_case("true"))
        }
        Some(serde_json::Value::Null) => 0,
        _ => existing,
    }
}

async fn list(
    Extension(user): Extension<CurrentUser>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;
    let rows = sqlx::query(
        "SELECT l.id, l.couple_id, l.user_id, l.title, l.recipient, l.content, l.favorite, \
                l.created_at, l.updated_at, \
                u.display_name AS author_name, \
                (u.avatar IS NOT NULL AND u.avatar <> '') AS author_has_avatar \
         FROM letters l JOIN users u ON u.id = l.user_id \
         WHERE l.couple_id = $1 \
         ORDER BY l.updated_at DESC, l.id DESC",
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
            map.insert("author_has_avatar".into(), json!(r.try_get::<bool, _>("author_has_avatar").unwrap_or(false)));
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
        "SELECT id, couple_id, user_id, title, recipient, content, favorite, created_at, updated_at \
         FROM letters WHERE id = $1 AND couple_id = $2",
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
    Json(payload): Json<LetterPayload>,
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
        return Err(AppError::validation("Isi surat wajib diisi."));
    }
    if content.chars().count() > 20_000 {
        return Err(AppError::validation("Isi surat terlalu panjang."));
    }
    let recipient = payload.recipient.as_deref().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    if let Some(ref r) = recipient {
        if r.chars().count() > 200 {
            return Err(AppError::validation("Penerima terlalu panjang."));
        }
    }

    let pool = db::get_pool().await?;
    let row = sqlx::query(
        "INSERT INTO letters (couple_id, user_id, title, recipient, content) \
         VALUES ($1, $2, $3, $4, $5) \
         RETURNING id, couple_id, user_id, title, recipient, content, favorite, created_at, updated_at",
    )
    .bind(couple_id)
    .bind(user.id)
    .bind(title.to_string())
    .bind(recipient)
    .bind(content.to_string())
    .fetch_one(pool)
    .await
    ?;

    Ok((axum::http::StatusCode::CREATED, Json(row_to_item(&row)?)))
}

async fn update(
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(payload): Json<LetterPayload>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;

    // Ambil existing untuk merge.
    let existing = sqlx::query_as::<_, (String, Option<String>, String, i32)>(
        "SELECT title, recipient, content, favorite FROM letters WHERE id = $1 AND couple_id = $2",
    )
    .bind(id)
    .bind(couple_id)
    .fetch_optional(pool)
    .await
    ?
    .ok_or_else(not_found)?;
    let (old_title, old_recipient, old_content, old_favorite) = existing;

    let title = match payload.title.as_deref() {
        Some(t) if t.trim().is_empty() => {
            return Err(AppError::validation("Judul wajib diisi."));
        }
        Some(t) => t.trim().to_string(),
        None => old_title,
    };
    if title.chars().count() > 200 {
        return Err(AppError::validation("Judul terlalu panjang."));
    }
    // `recipient` nullable: string kosong berarti hapus penerima.
    let recipient = match payload.recipient.as_deref() {
        Some(r) => {
            let r = r.trim();
            if r.is_empty() {
                None
            } else {
                Some(r.to_string())
            }
        }
        None => old_recipient,
    };
    if let Some(ref r) = recipient {
        if r.chars().count() > 200 {
            return Err(AppError::validation("Penerima terlalu panjang."));
        }
    }
    let content = match payload.content.as_deref() {
        Some(c) if c.trim().is_empty() => {
            return Err(AppError::validation("Isi surat wajib diisi."));
        }
        Some(c) => c.trim().to_string(),
        None => old_content,
    };
    if content.chars().count() > 20_000 {
        return Err(AppError::validation("Isi surat terlalu panjang."));
    }
    let favorite = favorite_flag(&payload.favorite, old_favorite);

    let row = sqlx::query(
        "UPDATE letters SET title = $3, recipient = $4, content = $5, favorite = $6, updated_at = now() \
         WHERE id = $1 AND couple_id = $2 \
         RETURNING id, couple_id, user_id, title, recipient, content, favorite, created_at, updated_at",
    )
    .bind(id)
    .bind(couple_id)
    .bind(title)
    .bind(recipient)
    .bind(content)
    .bind(favorite)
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
    let result = sqlx::query("DELETE FROM letters WHERE id = $1 AND couple_id = $2")
        .bind(id)
        .bind(couple_id)
        .execute(pool)
        .await
        ?;
    if result.rows_affected() == 0 {
        return Err(not_found());
    }
    Ok(Json(json!({ "message": "Surat dihapus." })))
}

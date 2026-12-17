//! Kenangan — setara `server-python/app/api/memories.py`.

use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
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
        .route("/:memory_id", get(get_one).put(update).delete(remove))
        .route("/:memory_id/photo", get(photo))
}

const CACHE_HEADER: &str = "private, max-age=31536000, immutable";

fn not_found() -> AppError {
    AppError::not_found("Kenangan tidak ditemukan.")
}

#[derive(Deserialize)]
struct QueryPage {
    #[serde(rename = "token")]
    _token: Option<String>,
}

// ------------------------------------------------------------ serialisasi

fn row_to_item_json(r: &sqlx::postgres::PgRow) -> ApiResult<Value> {
    use sqlx::Row;
    let has_photo: bool = r.try_get("has_photo").unwrap_or(false);
    Ok(json!({
        "id": r.try_get::<i64, _>("id")?,
        "user_id": r.try_get::<i64, _>("user_id")?,
        "title": r.try_get::<String, _>("title")?,
        "memory_date": r.try_get::<Option<String>, _>("memory_date")?,
        "description": r.try_get::<Option<String>, _>("description")?,
        "created_at": ts(r.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at")?),
        "has_photo": has_photo,
    }))
}

async fn list(
    Extension(user): Extension<CurrentUser>,
    _query: Query<QueryPage>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;
    let rows = sqlx::query(
        "SELECT m.id, m.user_id, m.title, m.memory_date, m.description, m.created_at, \
                (m.photo IS NOT NULL AND m.photo <> '') AS has_photo, \
                u.display_name AS author_name, \
                (u.avatar IS NOT NULL AND u.avatar <> '') AS author_has_avatar \
         FROM memories m JOIN users u ON u.id = m.user_id \
         WHERE m.couple_id = $1 \
         ORDER BY COALESCE(NULLIF(m.memory_date, '')::date, m.created_at::date) DESC, m.id DESC",
    )
    .bind(couple_id)
    .fetch_all(pool)
    .await
    ?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        use sqlx::Row;
        let mut item = row_to_item_json(&r)?;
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
        "SELECT id, user_id, title, memory_date, description, created_at, \
                (photo IS NOT NULL AND photo <> '') AS has_photo \
         FROM memories WHERE id = $1 AND couple_id = $2",
    )
    .bind(id)
    .bind(couple_id)
    .fetch_optional(pool)
    .await
    ?
    .ok_or_else(not_found)?;
    Ok(Json(row_to_item_json(&row)?))
}

#[derive(Deserialize)]
struct MemoryPayload {
    title: Option<String>,
    memory_date: Option<String>,
    description: Option<String>,
    photo: Option<String>,
}

async fn create(
    Extension(user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Json(payload): Json<MemoryPayload>,
) -> Result<impl IntoResponse, AppError> {
    let couple_id = couple_of(&user)?;

    let title = payload.title.as_deref().unwrap_or("").trim();
    if title.is_empty() {
        return Err(AppError::validation("Judul wajib diisi."));
    }
    if title.chars().count() > 200 {
        return Err(AppError::validation("Judul terlalu panjang."));
    }

    let memory_date = match payload.memory_date.as_deref() {
        Some(d) if !d.trim().is_empty() => {
            Some(validate_iso_date(d).ok_or_else(|| AppError::validation("Tanggal kenangan harus berupa tanggal yang valid (YYYY-MM-DD)."))?)
        }
        _ => None,
    };

    let description = payload.description.as_deref().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    if let Some(ref d) = description {
        if d.chars().count() > 20_000 {
            return Err(AppError::validation("Deskripsi terlalu panjang."));
        }
    }

    let photo = payload.photo.as_deref().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    if photo.is_some() {
        // rate limit upload per user
        state.limiters.upload.hit(&format!("upload:{}", user.id))?;
        if !crate::api::is_valid_image_data_url(photo.as_deref().unwrap_or("")) {
            return Err(AppError::validation("Format foto tidak dikenali. Gunakan data URL gambar."));
        }
    }

    let pool = db::get_pool().await?;
    let row = sqlx::query(
        "INSERT INTO memories (couple_id, user_id, title, memory_date, description, photo) \
         VALUES ($1, $2, $3, $4, $5, $6) \
         RETURNING id, user_id, title, memory_date, description, created_at, \
                   (photo IS NOT NULL AND photo <> '') AS has_photo",
    )
    .bind(couple_id)
    .bind(user.id)
    .bind(title.to_string())
    .bind(memory_date)
    .bind(description)
    .bind(photo)
    .fetch_one(pool)
    .await
    ?;

    Ok((axum::http::StatusCode::CREATED, Json(row_to_item_json(&row)?)))
}

async fn update(
    Extension(user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(payload): Json<MemoryPayload>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;

    // Ambil baris lama untuk merge field yang tidak diisi.
    let existing = sqlx::query_as::<_, (String, Option<String>, Option<String>, Option<String>)>(
        "SELECT title, memory_date, description, photo FROM memories WHERE id = $1 AND couple_id = $2",
    )
    .bind(id)
    .bind(couple_id)
    .fetch_optional(pool)
    .await
    ?
    .ok_or_else(not_found)?;
    let (old_title, old_date, old_desc, old_photo) = existing;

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

    // Field nullable: string kosong eksplisit berarti hapus nilainya.
    let memory_date = match payload.memory_date.as_deref() {
        Some(d) if d.trim().is_empty() => None,
        Some(d) => Some(validate_iso_date(d).ok_or_else(|| {
            AppError::validation("Tanggal kenangan harus berupa tanggal yang valid (YYYY-MM-DD).")
        })?),
        None => old_date,
    };

    let description = match payload.description.as_deref() {
        Some(d) => {
            let d = d.trim();
            if d.is_empty() {
                None
            } else {
                Some(d.to_string())
            }
        }
        None => old_desc,
    };
    if let Some(ref d) = description {
        if d.chars().count() > 20_000 {
            return Err(AppError::validation("Deskripsi terlalu panjang."));
        }
    }

    let photo = match payload.photo.as_deref() {
        Some(p) if p.trim().is_empty() => None,
        Some(p) => {
            state.limiters.upload.hit(&format!("upload:{}", user.id))?;
            if !crate::api::is_valid_image_data_url(p) {
                return Err(AppError::validation("Format foto tidak dikenali. Gunakan data URL gambar."));
            }
            Some(p.trim().to_string())
        }
        None => old_photo,
    };

    let row = sqlx::query(
        "UPDATE memories SET title = $3, memory_date = $4, description = $5, photo = $6 \
         WHERE id = $1 AND couple_id = $2 \
         RETURNING id, user_id, title, memory_date, description, created_at, \
                   (photo IS NOT NULL AND photo <> '') AS has_photo",
    )
    .bind(id)
    .bind(couple_id)
    .bind(title)
    .bind(memory_date)
    .bind(description)
    .bind(photo)
    .fetch_one(pool)
    .await
    ?;

    Ok(Json(row_to_item_json(&row)?))
}

async fn remove(
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;
    let result = sqlx::query("DELETE FROM memories WHERE id = $1 AND couple_id = $2")
        .bind(id)
        .bind(couple_id)
        .execute(pool)
        .await
        ?;
    if result.rows_affected() == 0 {
        return Err(not_found());
    }
    Ok(Json(json!({ "message": "Kenangan dihapus." })))
}

async fn photo(
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;
    // `photo` boleh NULL (kenangan tanpa foto) — decode sebagai Option agar
    // baris tanpa foto menghasilkan 404, bukan error 500 karena NULL.
    let data_url: String = sqlx::query_scalar::<_, Option<String>>(
        "SELECT photo FROM memories WHERE id = $1 AND couple_id = $2",
    )
    .bind(id)
    .bind(couple_id)
    .fetch_optional(pool)
    .await
    ?
    .flatten()
    .ok_or_else(|| AppError::not_found("Foto tidak ditemukan."))?;

    let Some((mime, bytes)) = crate::api::image_payload(&data_url) else {
        return Err(AppError::validation("Format foto tidak dikenali."));
    };

    let mut response = ([(header::CONTENT_TYPE, mime)], bytes).into_response();
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static(CACHE_HEADER),
    );
    Ok(response)
}

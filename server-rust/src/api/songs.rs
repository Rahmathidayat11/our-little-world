//! Lagu — setara `server-python/app/api/songs.py`.

use axum::extract::Path;
use axum::response::IntoResponse;
use axum::routing::{delete, get, post};
use axum::{Extension, Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use url::Url;

use crate::api::ts;
use crate::db;
use crate::error::{AppError, ApiResult};
use crate::jwt::{couple_of, CurrentUser};
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/{song_id}", delete(remove))
}

fn not_found() -> AppError {
    AppError::not_found("Lagu tidak ditemukan.")
}

#[derive(Deserialize)]
struct SongPayload {
    url: Option<String>,
    title: Option<String>,
    artist: Option<String>,
}

fn row_to_item(r: &sqlx::postgres::PgRow) -> ApiResult<Value> {
    use sqlx::Row;
    Ok(json!({
        "id": r.try_get::<i64, _>("id")?,
        "couple_id": r.try_get::<i64, _>("couple_id")?,
        "user_id": r.try_get::<i64, _>("user_id")?,
        "title": r.try_get::<String, _>("title")?,
        "artist": r.try_get::<Option<String>, _>("artist")?,
        "url": r.try_get::<String, _>("url")?,
        "created_at": ts(r.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at")?),
    }))
}

fn validate_url(value: &str) -> Result<String, AppError> {
    let value = value.trim();
    if value.len() < 5 || value.len() > 2000 {
        return Err(AppError::validation("Tautan terlalu panjang."));
    }
    if !(value.starts_with("http://") || value.starts_with("https://")) {
        return Err(AppError::validation("Tautan harus dimulai dengan http:// atau https://"));
    }
    let parsed = Url::parse(value).map_err(|_| AppError::validation("Tautan tidak valid."))?;
    if parsed.host_str().is_none() {
        return Err(AppError::validation("Tautan tidak valid."));
    }
    Ok(value.to_string())
}

async fn list(
    Extension(user): Extension<CurrentUser>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;
    let rows = sqlx::query(
        "SELECT s.id, s.couple_id, s.user_id, s.title, s.artist, s.url, s.created_at, \
                u.display_name AS added_by \
         FROM songs s JOIN users u ON u.id = s.user_id \
         WHERE s.couple_id = $1 \
         ORDER BY s.id DESC",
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
            map.insert("added_by".into(), json!(r.try_get::<String, _>("added_by").unwrap_or_default()));
        }
        out.push(item);
    }
    Ok(Json(json!(out)))
}

async fn create(
    Extension(user): Extension<CurrentUser>,
    Json(payload): Json<SongPayload>,
) -> Result<impl IntoResponse, AppError> {
    let couple_id = couple_of(&user)?;

    let url = validate_url(payload.url.as_deref().unwrap_or(""))?;
    let title = match payload.title.as_deref() {
        Some(t) if !t.trim().is_empty() => t.trim().to_string(),
        _ => "Lagu Spotify".to_string(),
    };
    let artist = match payload.artist.as_deref() {
        Some(a) if !a.trim().is_empty() => Some(a.trim().to_string()),
        _ => None,
    };

    let pool = db::get_pool().await?;
    let row = sqlx::query(
        "INSERT INTO songs (couple_id, user_id, title, artist, url) \
         VALUES ($1, $2, $3, $4, $5) \
         RETURNING id, couple_id, user_id, title, artist, url, created_at",
    )
    .bind(couple_id)
    .bind(user.id)
    .bind(title)
    .bind(artist)
    .bind(url)
    .fetch_one(pool)
    .await
    ?;

    Ok((axum::http::StatusCode::CREATED, Json(row_to_item(&row)?)))
}

async fn remove(
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let pool = db::get_pool().await?;
    let result = sqlx::query("DELETE FROM songs WHERE id = $1 AND couple_id = $2")
        .bind(id)
        .bind(couple_id)
        .execute(pool)
        .await
        ?;
    if result.rows_affected() == 0 {
        return Err(not_found());
    }
    Ok(Json(json!({ "message": "Lagu dihapus." })))
}

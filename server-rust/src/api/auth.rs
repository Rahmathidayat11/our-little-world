//! Autentikasi — setara `server-python/app/api/auth.py`.

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::api::shared;
use crate::api::ts;
use crate::db;
use crate::error::{AppError, ApiResult};
use crate::jwt::{create_access_token, CurrentUser};
use crate::rate_limit::client_ip;
use crate::security::{hash_password, normalize_couple_code, verify_password, MAX_COUPLE_MEMBERS};
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/me", get(me))
        .route("/logout", post(logout))
}

#[derive(Debug, Deserialize)]
pub struct RegisterPayload {
    username: Option<String>,
    password: Option<String>,
    display_name: Option<String>,
    invite_code: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LoginPayload {
    username: Option<String>,
    password: Option<String>,
}

fn validate_username(username: &str) -> Result<String, AppError> {
    let username = username.trim();
    if username.is_empty() {
        return Err(AppError::validation("Username wajib diisi."));
    }
    let len = username.chars().count();
    if len < 3 {
        return Err(AppError::validation("Username terlalu pendek."));
    }
    if len > 32 {
        return Err(AppError::validation("Username terlalu panjang."));
    }
    if !username.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-') {
        return Err(AppError::validation("Username hanya boleh huruf, angka, titik, strip, atau garis bawah."));
    }
    Ok(username.to_ascii_lowercase())
}

fn validate_password(password: &str) -> Result<String, AppError> {
    let password = password.trim();
    if password.is_empty() {
        return Err(AppError::validation("Password wajib diisi."));
    }
    if password.chars().count() < 8 {
        return Err(AppError::validation("Password terlalu pendek."));
    }
    Ok(password.to_string())
}

fn sqlx_is_unique_violation(e: &sqlx::Error) -> bool {
    matches!(e, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505"))
}

pub async fn register(State(state): State<AppState>, headers: HeaderMap, Json(payload): Json<RegisterPayload>) -> Result<impl IntoResponse, AppError> {
    let ip = client_ip(&headers);

    // Rate limit: 10 / jam per IP
    state.limiters.register.hit(&format!("register:{ip}"))?;

    let username = payload.username.ok_or_else(|| AppError::validation("Username wajib diisi."))?;
    let password = payload.password.ok_or_else(|| AppError::validation("Password wajib diisi."))?;
    let display_name = payload.display_name.unwrap_or_default();
    let invite_code = payload.invite_code.ok_or_else(|| AppError::validation("Kode pasangan wajib diisi."))?;

    let username = validate_username(&username)?;
    let password = validate_password(&password)?;

    let code = normalize_couple_code(&invite_code);
    let couple_id = shared::couple_by_code(&code).await?.ok_or_else(|| AppError::forbidden("Kode pasangan salah."))?;

    // Pastikan pasangan belum penuh
    let member_count = shared::couple_member_count(couple_id).await?;
    if member_count >= MAX_COUPLE_MEMBERS {
        return Err(AppError::forbidden("Kode pasangan ini sudah dipakai. Setiap pasangan hanya untuk dua orang."));
    }

    // Cek username unik (lowercase)
    if shared::user_by_username(&username).await?.is_some() {
        return Err(AppError::conflict("Username sudah terdaftar."));
    }

    let password_hash = hash_password(&password)?;
    let display_name = if display_name.trim().is_empty() {
        username.clone()
    } else {
        display_name.trim().to_string()
    };

    let pool = db::get_pool().await?;
    let row = sqlx::query_as::<_, (i64, String, String, Option<String>, chrono::DateTime<chrono::Utc>, bool)>(
        "INSERT INTO users (couple_id, username, password_hash, display_name) VALUES ($1, $2, $3, $4) \
         RETURNING id, username, display_name, bio, created_at, (avatar IS NOT NULL AND avatar <> '')",
    )
    .bind(couple_id)
    .bind(&username)
    .bind(password_hash)
    .bind(&display_name)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        if sqlx_is_unique_violation(&e) {
            return AppError::conflict("Username sudah terdaftar.");
        }
        AppError::from(e)
    })?;

    let (id, uname, dname, bio, created_at, has_avatar) = row;
    let user = json!({
        "id": id,
        "username": uname,
        "display_name": dname,
        "bio": bio,
        "created_at": ts(created_at),
        "has_avatar": has_avatar,
    });

    let (token, _) = create_access_token(id, &username)?;

    Ok((
        axum::http::StatusCode::CREATED,
        Json(json!({
            "token": token,
            "user": user,
            "joined_existing": true,
        })),
    ))
}

pub async fn login(State(state): State<AppState>, headers: HeaderMap, Json(payload): Json<LoginPayload>) -> Result<impl IntoResponse, AppError> {
    let ip = client_ip(&headers);

    // Rate limit: 10 / 15 menit per IP
    state.limiters.login.hit(&format!("login:{ip}"))?;

    let username = validate_username(&payload.username.as_deref().unwrap_or(""))?;
    let password = validate_password(payload.password.as_deref().unwrap_or(""))?;

    let Some((id, _couple_id, uname, password_hash, display_name, bio, avatar, created_at)) = shared::user_by_username(&username).await?
    else {
        return Err(AppError::auth("Username atau password salah."));
    };

    if !verify_password(&password, &password_hash) {
        return Err(AppError::auth("Username atau password salah."));
    }

    let has_avatar = avatar.is_some();
    let user = json!({
        "id": id,
        "username": uname,
        "display_name": display_name,
        "bio": bio,
        "created_at": ts(created_at),
        "has_avatar": has_avatar,
    });

    let (token, _) = create_access_token(id, &username)?;

    Ok(Json(json!({
        "token": token,
        "user": user,
        "joined_existing": Value::Null,
    })))
}

pub async fn me(Extension(user): Extension<CurrentUser>) -> Json<Value> {
    Json(json!({
        "user": {
            "id": user.id,
            "username": user.username,
            "display_name": user.display_name,
            "bio": user.bio,
            "has_avatar": user.has_avatar,
        }
    }))
}

pub async fn logout() -> Json<Value> {
    Json(json!({ "message": "Sesi berhasil diakhiri." }))
}

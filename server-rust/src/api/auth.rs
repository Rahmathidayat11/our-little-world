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
use crate::error::AppError;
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
    // Kode pasangan opsional: tanpa kode → akun berdiri sendiri dengan kode baru.
    let invite_code = payload.invite_code.unwrap_or_default();

    let username = validate_username(&username)?;
    let password = validate_password(&password)?;

    // Cek username unik (lowercase) — unik lintas seluruh pengguna.
    if shared::user_by_username(&username).await?.is_some() {
        return Err(AppError::conflict("Username sudah terdaftar."));
    }

    let password_hash = hash_password(&password)?;
    let display_name = if display_name.trim().is_empty() {
        username.clone()
    } else {
        display_name.trim().to_string()
    };

    let code = normalize_couple_code(&invite_code);
    let joined_existing = !code.is_empty();

    let (id, couple_code) = if joined_existing {
        // Bergabung ke pasangan milik orang lain lewat kode.
        let couple_id = shared::couple_by_code(&code)
            .await?
            .ok_or_else(|| AppError::forbidden("Kode pasangan salah."))?;

        let member_count = shared::couple_member_count(couple_id).await?;
        if member_count >= MAX_COUPLE_MEMBERS {
            return Err(AppError::forbidden("Kode pasangan ini sudah dipakai. Setiap pasangan hanya untuk dua orang."));
        }

        let pool = db::get_pool().await?;
        let id = sqlx::query_scalar::<_, i64>(
            "INSERT INTO users (couple_id, username, password_hash, display_name) VALUES ($1, $2, $3, $4) \
             RETURNING id",
        )
        .bind(couple_id)
        .bind(&username)
        .bind(&password_hash)
        .bind(&display_name)
        .fetch_one(pool)
        .await
        .map_err(|e| {
            if sqlx_is_unique_violation(&e) {
                return AppError::conflict("Username sudah terdaftar.");
            }
            AppError::from(e)
        })?;

        (id, Some(code))
    } else {
        // Tanpa kode: buat pasangan baru (kode otomatis) untuk akun ini.
        let (_couple_id, id, code) =
            shared::create_couple_with_user(&username, &password_hash, &display_name).await?;
        (id, Some(code))
    };

    let user = shared::public_user_json_by_id(id)
        .await?
        .ok_or_else(|| AppError::Internal("Gagal memuat data pengguna.".to_string()))?;

    let (token, _) = create_access_token(id, &username)?;

    Ok((
        axum::http::StatusCode::CREATED,
        Json(json!({
            "token": token,
            "user": user,
            "couple_code": couple_code,
            "joined_existing": joined_existing,
        })),
    ))
}

pub async fn login(State(state): State<AppState>, headers: HeaderMap, Json(payload): Json<LoginPayload>) -> Result<impl IntoResponse, AppError> {
    let ip = client_ip(&headers);

    // Rate limit: 10 / 15 menit per IP
    state.limiters.login.hit(&format!("login:{ip}"))?;

    // Kredensial salah tidak boleh membocorkan aturan internal (panjang/format):
    // semua kegagalan → 401, bukan 400.
    let username = payload.username.as_deref().unwrap_or("").trim().to_ascii_lowercase();
    let password = payload.password.as_deref().unwrap_or("").trim();
    if username.is_empty() || password.is_empty() {
        return Err(AppError::auth("Username atau password salah."));
    }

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

pub async fn me(Extension(user): Extension<CurrentUser>) -> Result<impl IntoResponse, AppError> {
    // Bentuk data harus identik dengan `login` agar sesi yang dipulihkan tidak
    // kehilangan field (mis. `created_at` yang dipakai halaman Profil).
    let data = shared::public_user_json_by_id(user.id)
        .await?
        .ok_or_else(|| AppError::not_found("Pengguna tidak ditemukan."))?;
    Ok(Json(json!({ "user": data })))
}

pub async fn logout() -> Json<Value> {
    Json(json!({ "message": "Sesi berhasil diakhiri." }))
}

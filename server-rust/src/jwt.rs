//! JWT & autentikasi — setara `server-python/app/security.py` (JWT) + `middleware/auth.py`.

use axum::extract::Request;
use axum::extract::State;
use axum::http::request::Parts;
use axum::middleware::Next;
use axum::response::Response;
use serde::{Deserialize, Serialize};

use crate::db;
use crate::db::settings;
use crate::error::{AppError, ApiResult};
use crate::AppState;

/// Klaim JWT — persis payload Python (`id`, `username`, `iat`, `exp`, `iss`, `sub`).
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub id: i64,
    pub username: String,
    pub iat: i64,
    pub exp: i64,
    pub iss: String,
    pub sub: String,
}

pub fn create_access_token(user_id: i64, username: &str) -> ApiResult<(String, i64)> {
    use jsonwebtoken::{encode, EncodingKey, Header};

    let settings = settings();
    let expires_in = settings.jwt_expires_minutes * 60;
    let now = chrono::Utc::now().timestamp();
    let claims = Claims {
        id: user_id,
        username: username.to_string(),
        iat: now,
        exp: now + expires_in,
        iss: "our-little-world".to_string(),
        sub: user_id.to_string(),
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(settings.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("gagal encode JWT: {e}")))?;
    Ok((token, expires_in))
}

/// Status pengguna yang sudah terverifikasi dari token.
#[derive(Debug, Clone)]
pub struct CurrentUser {
    pub id: i64,
    pub couple_id: Option<i64>,
    pub username: String,
    pub display_name: String,
    pub bio: Option<String>,
    pub has_avatar: bool,
}

/// Ekstrak token dari header `Authorization: Bearer ...`, atau `?token=` untuk GET
/// (dipakai img src). Setara `_extract_token` Python.
fn extract_token(parts: &Parts) -> Option<String> {
    // Jangan pakai `?` di sini: header yang absen harus lanjut ke fallback
    // `?token=`, bukan langsung mengembalikan None.
    if let Some(header) = parts
        .headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    {
        if let Some(token) = header.strip_prefix("Bearer ").or_else(|| header.strip_prefix("bearer ")) {
            let token = token.trim();
            if !token.is_empty() {
                return Some(token.to_string());
            }
        }
    }
    // fallback query ?token=... hanya untuk GET (img src).
    if parts.method == axum::http::Method::GET {
        if let Some(uri) = parts.uri.query() {
            let params: std::collections::HashMap<String, String> =
                serde_urlencoded::from_str(uri).unwrap_or_default();
            if let Some(t) = params.get("token") {
                let t = t.trim();
                if !t.is_empty() {
                    return Some(t.to_string());
                }
            }
        }
    }
    None
}

fn decode_token(token: &str) -> ApiResult<Claims> {
    use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};

    let settings = db::settings();
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_issuer(&["our-little-world"]);
    validation.set_required_spec_claims(&["exp", "iat", "sub", "id"]);

    decode::<Claims>(
        token,
        &DecodingKey::from_secret(settings.jwt_secret.as_bytes()),
        &validation,
    )
    .map(|d| d.claims)
    .map_err(|_| AppError::auth("Sesi tidak valid atau telah berakhir."))
}

/// Verifikasi JWT (dari header/query) lalu muat data pengguna dari database.
pub async fn authenticate(State(_): State<AppState>, parts: &Parts) -> ApiResult<CurrentUser> {
    let token = extract_token(parts).ok_or_else(|| AppError::auth("Token tidak ditemukan. Silakan login kembali."))?;
    let claims = decode_token(&token)?;

    let pool = db::get_pool().await?;
    let row = sqlx::query_as::<_, (i64, Option<i64>, String, String, Option<String>, bool)>(
        "SELECT id, couple_id, username, display_name, bio, \
         (avatar IS NOT NULL AND avatar <> '') FROM users WHERE id = $1",
    )
    .bind(claims.id)
    .fetch_optional(pool)
    .await
    ?;

    match row {
        Some((id, couple_id, username, display_name, bio, has_avatar)) => Ok(CurrentUser {
            id,
            couple_id,
            username,
            display_name,
            bio,
            has_avatar,
        }),
        None => Err(AppError::auth("Akun tidak ditemukan.")),
    }
}

/// Middleware Axum: sisipkan `Extension<CurrentUser>` untuk semua /api kecuali publik.
pub async fn auth_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let path = req.uri().path().to_string();
    let is_api = path == "/api" || path.starts_with("/api/");
    // Perbandingan harus persis: prefix check akan meloloskan path seperti
    // `/api/auth/login-anything` tanpa autentikasi sama sekali.
    let public_api = matches!(
        path.trim_end_matches('/'),
        "/api" | "/api/auth/login" | "/api/auth/register" | "/api/health" | "/api/ready"
    );

    if !is_api || public_api {
        return Ok(next.run(req).await);
    }

    let (parts, body) = req.into_parts();
    let user = authenticate(State(state), &parts).await?;
    let mut req = Request::from_parts(parts, body);
    req.extensions_mut().insert(user);
    Ok(next.run(req).await)
}

/// Pastikan user terhubung ke pasangan (403 bila tidak).
pub fn couple_of(user: &CurrentUser) -> ApiResult<i64> {
    user.couple_id.ok_or_else(|| AppError::forbidden("Akun ini belum terhubung ke pasangan."))
}

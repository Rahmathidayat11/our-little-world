//! Kesalahan aplikasi → JSON `{"error": "..."}` ala backend Python.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

pub const GENERIC_ERROR: &str = "Terjadi kesalahan pada server.";

#[derive(Debug, Clone)]
pub enum AppError {
    /// 400 — data tidak valid
    Validation(String),
    /// 401 — autentikasi gagal (+ header WWW-Authenticate)
    Auth(String),
    /// 403 — akses ditolak
    Forbidden(String),
    /// 404 — data tidak ditemukan
    NotFound(String),
    /// 409 — konflik (mis. username sudah ada)
    Conflict(String),
    /// 413 — body terlalu besar
    TooLarge(String),
    /// 429 — rate limit (dengan Retry-After)
    RateLimit { message: String, retry_after: u64 },
    /// 500 — kesalahan tak terduga
    Internal(String),
}

impl AppError {
    pub fn validation(msg: impl Into<String>) -> Self {
        Self::Validation(msg.into())
    }
    pub fn auth(msg: impl Into<String>) -> Self {
        Self::Auth(msg.into())
    }
    pub fn forbidden(msg: impl Into<String>) -> Self {
        Self::Forbidden(msg.into())
    }
    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::NotFound(msg.into())
    }
    pub fn conflict(msg: impl Into<String>) -> Self {
        Self::Conflict(msg.into())
    }
}

impl From<anyhow::Error> for AppError {
    fn from(e: anyhow::Error) -> Self {
        tracing::error!("kesalahan internal: {e:#}");
        Self::Internal(e.to_string())
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        tracing::error!("kesalahan database: {e:#}");
        Self::Internal(e.to_string())
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Validation(m)
            | Self::Auth(m)
            | Self::Forbidden(m)
            | Self::NotFound(m)
            | Self::Conflict(m)
            | Self::TooLarge(m) => write!(f, "{m}"),
            Self::RateLimit { message, .. } => write!(f, "{message}"),
            Self::Internal(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Internal(_) => None,
            _ => None,
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message, headers) = match self {
            Self::Validation(m) => (StatusCode::BAD_REQUEST, m, vec![]),
            Self::Auth(m) => (
                StatusCode::UNAUTHORIZED,
                m,
                vec![("www-authenticate".to_string(), "Bearer".to_string())],
            ),
            Self::Forbidden(m) => (StatusCode::FORBIDDEN, m, vec![]),
            Self::NotFound(m) => (StatusCode::NOT_FOUND, m, vec![]),
            Self::Conflict(m) => (StatusCode::CONFLICT, m, vec![]),
            Self::TooLarge(m) => (StatusCode::PAYLOAD_TOO_LARGE, m, vec![]),
            Self::RateLimit { message, retry_after } => (
                StatusCode::TOO_MANY_REQUESTS,
                message,
                vec![("retry-after".to_string(), retry_after.to_string())],
            ),
            Self::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, GENERIC_ERROR.to_string(), vec![]),
        };

        let mut response = (status, Json(json!({ "error": message }))).into_response();
        for (name, value) in headers {
            if let Ok(name) = http::header::HeaderName::from_bytes(name.as_bytes()) {
                if let Ok(value) = http::header::HeaderValue::from_str(&value) {
                    response.headers_mut().insert(name, value);
                }
            }
        }
        response
    }
}

pub type ApiResult<T> = Result<T, AppError>;

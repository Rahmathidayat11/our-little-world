//! Health check — setara `server-python/app/api/health.py`.

use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};

use crate::db;
use crate::error::ApiResult;
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(health))
        .route("/ready", get(ready))
}

pub async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "app": "Our Little World" }))
}

pub async fn ready() -> ApiResult<(axum::http::StatusCode, Json<Value>)> {
    if db::db_healthy().await {
        Ok((axum::http::StatusCode::OK, Json(json!({
            "status": "ready",
            "database": "ok",
        }))))
    } else {
        Ok((axum::http::StatusCode::SERVICE_UNAVAILABLE, Json(json!({
            "status": "unavailable",
            "database": "down",
        }))))
    }
}

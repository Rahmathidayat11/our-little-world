//! Entry point server — setara `server-python/app/main.py`.

use axum::extract::State;
use axum::http::{header, StatusCode};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::timeout::TimeoutLayer;

use olw_server::api;
use olw_server::config::MAX_BODY_BYTES;
use olw_server::db;
use olw_server::error::AppError;
use olw_server::jwt;
use olw_server::AppState;

use std::net::SocketAddr;
use std::time::Duration;

async fn api_root() -> Json<Value> {
    Json(json!({
        "name": "Our Little World API",
        "version": "1.0.0",
        "status": "ok",
    }))
}

/// SPA fallback: apapun di luar /api → index.html (jika serve_client aktif).
async fn spa_fallback(State(state): State<AppState>) -> Result<Response, AppError> {
    if !state.serve_client {
        return Err(AppError::not_found("Endpoint tidak ditemukan."));
    }
    Ok(serve_index(&state))
}

fn serve_index(state: &AppState) -> Response {
    match state.dist_dir {
        Some(ref dir) => {
            let path = dir.join("index.html");
            match std::fs::read(&path) {
                Ok(data) => (
                    [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
                    data,
                )
                    .into_response(),
                Err(e) => {
                    tracing::warn!("index.html tidak ditemukan di {}: {e}", path.display());
                    (
                        StatusCode::NOT_FOUND,
                        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
                        "Index tidak ditemukan.".to_string(),
                    )
                        .into_response()
                }
            }
        }
        None => (
            StatusCode::SERVICE_UNAVAILABLE,
            [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
            "Frontend tidak di-serve oleh server ini.".to_string(),
        )
            .into_response(),
    }
}

fn build_router() -> Router {
    let settings = db::settings();
    let state = AppState::from_settings(settings);

    // CORS
    let origins: Vec<header::HeaderValue> = state
        .client_origins
        .iter()
        .filter_map(|o| o.parse().ok())
        .collect();
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([
            axum::http::Method::GET,
            axum::http::Method::POST,
            axum::http::Method::PUT,
            axum::http::Method::PATCH,
            axum::http::Method::DELETE,
            axum::http::Method::OPTIONS,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            header::ACCEPT,
            header::ORIGIN,
        ]);

    let api_router = Router::new()
        // Health check publik.
        .route("/health", get(api::health::health))
        .route("/ready", get(api::health::ready))
        .route("/auth/login", axum::routing::post(api::auth::login))
        .route("/auth/register", axum::routing::post(api::auth::register))
        .route("/auth/me", axum::routing::get(api::auth::me))
        .route("/auth/logout", axum::routing::post(api::auth::logout))
        .merge(api::dashboard::router())
        .merge(api::memories::router())
        .merge(api::letters::router())
        .merge(api::open_when::router())
        .merge(api::daily_question::router())
        .merge(api::activities::router())
        .merge(api::important_dates::router())
        .merge(api::surprises::router())
        .merge(api::songs::router())
        .merge(api::profile::router())
        // Semua route API butuh auth kecuali yang publik (health, ready, login, register).
        .layer(middleware::from_fn_with_state(state.clone(), jwt::auth_middleware))
        .layer(RequestBodyLimitLayer::new(MAX_BODY_BYTES as usize));

    let router = Router::new()
        .route("/api", get(api_root))
        .nest("/api", api_router)
        .fallback(spa_fallback)
        .layer(cors)
        .layer(TimeoutLayer::new(Duration::from_secs(60)))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            header::HeaderValue::from_static("nosniff"),
        ))
        .with_state(state);

    router
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Logging.
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let settings = db::settings();

    // Inisialisasi skema database (retry di dalam). Gagal → berhenti.
    if let Err(e) = db::init_schema().await {
        tracing::error!("Gagal inisialisasi database: {e}");
        std::process::exit(1);
    }

    let app = build_router();

    let addr = SocketAddr::from(([0, 0, 0, 0], settings.port));
    tracing::info!("Our Little World API siap di http://{addr} (env={})", settings.env);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

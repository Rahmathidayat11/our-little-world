//! Entry point server — setara `server-python/app/main.py`.

use axum::extract::State;
use axum::http::{header, StatusCode};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};
use tower_http::compression::CompressionLayer;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::services::{ServeDir, ServeFile};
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
    Ok(serve_index(&state).await)
}

/// Route `/api/...` yang tidak dikenal harus tetap JSON 404, bukan tertangkap
/// fallback SPA (index.html 200) yang membingungkan klien API.
async fn api_not_found() -> AppError {
    AppError::not_found("Endpoint tidak ditemukan.")
}

async fn serve_index(state: &AppState) -> Response {
    match state.dist_dir {
        Some(ref dir) => {
            let path = dir.join("index.html");
            match tokio::fs::read(&path).await {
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
        // Info root API (publik).
        .route("/", get(api_root))
        // Health check publik.
        .route("/health", get(api::health::health))
        .route("/ready", get(api::health::ready))
        .route("/auth/login", axum::routing::post(api::auth::login))
        .route("/auth/register", axum::routing::post(api::auth::register))
        .route("/auth/me", axum::routing::get(api::auth::me))
        .route("/auth/logout", axum::routing::post(api::auth::logout))
        .nest("/dashboard", api::dashboard::router())
        .nest("/memories", api::memories::router())
        .nest("/letters", api::letters::router())
        .nest("/open-when", api::open_when::router())
        .nest("/daily-question", api::daily_question::router())
        .nest("/activities", api::activities::router())
        .nest("/important-dates", api::important_dates::router())
        .nest("/surprises", api::surprises::router())
        .nest("/songs", api::songs::router())
        .nest("/profile", api::profile::router())
        // Fallback di dalam router API: path `/api/*` yang tidak cocok tetap 404 JSON.
        .fallback(api_not_found)
        // Batas ukuran body (upload foto/avatar).
        .layer(RequestBodyLimitLayer::new(MAX_BODY_BYTES as usize));

    // Auth middleware dipasang di router luar: saat di dalam `nest`, path sudah
    // kehilangan prefix "/api" sehingga pengecekan path harus melihat URI asli.
    let mut router = Router::new().nest("/api", api_router);

    // Serve file statis hasil build Vite; path tak dikenal → index.html (SPA).
    match (state.serve_client, state.dist_dir.clone()) {
        (true, Some(dir)) => {
            let index = dir.join("index.html");
            // `fallback` (bukan `not_found_service`) supaya index.html disajikan
            // dengan status 200, bukan tetap 404.
            router = router.fallback_service(ServeDir::new(dir).fallback(ServeFile::new(index)));
        }
        _ => {
            router = router.fallback(spa_fallback);
        }
    }

    router
        // Semua route API butuh auth kecuali yang publik (health, ready, login, register).
        .layer(middleware::from_fn_with_state(state.clone(), jwt::auth_middleware))
        .layer(cors)
        .layer(TimeoutLayer::new(Duration::from_secs(60)))
        .layer(CompressionLayer::new())
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            header::HeaderValue::from_static("nosniff"),
        ))
        .with_state(state)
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

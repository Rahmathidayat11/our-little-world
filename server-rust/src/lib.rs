//! Our Little World — backend Rust (pengganti FastAPI).

pub mod api;
pub mod config;
pub mod dates;
pub mod db;
pub mod error;
pub mod jwt;
pub mod questions;
pub mod rate_limit;
pub mod security;

use std::path::PathBuf;

/// State aplikasi Axum.
#[derive(Clone)]
pub struct AppState {
    pub limiters: rate_limit::RateLimiters,
    pub serve_client: bool,
    pub dist_dir: Option<PathBuf>,
    pub client_origins: Vec<String>,
}

impl AppState {
    pub fn from_settings(s: &config::Settings) -> Self {
        Self {
            limiters: rate_limit::RateLimiters::default(),
            serve_client: s.serve_client_dist,
            dist_dir: s.dist_dir.clone(),
            client_origins: s.client_origins.clone(),
        }
    }
}

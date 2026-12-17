//! Konfigurasi dari environment — setara `server-python/app/config.py`.

use std::path::PathBuf;
use std::sync::OnceLock;

use chrono_tz::Tz;

pub const MAX_BODY_BYTES: u64 = 12 * 1024 * 1024; // sedikit di atas 10 MB milik Node

#[derive(Debug, Clone)]
pub struct Settings {
    pub env: String,
    pub is_production: bool,
    pub port: u16,
    pub jwt_secret: String,
    pub jwt_expires_minutes: i64,
    pub database_url: String,
    pub db_pool_min: u32,
    pub db_pool_max: u32,
    pub client_origins: Vec<String>,
    pub log_level: String,
    pub serve_client_dist: bool,
    pub dist_dir: Option<PathBuf>,
    pub timezone_name: String,
}

fn as_bool(value: Option<&str>) -> bool {
    matches!(
        value.unwrap_or("").trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "on"
    )
}

fn as_int(value: Option<&str>, default: i64) -> i64 {
    value
        .and_then(|v| v.trim().parse::<i64>().ok())
        .unwrap_or(default)
}

pub fn load_settings() -> Settings {
    // Muat .env bila ada (di folder kerja / server-rust).
    let _ = dotenvy::dotenv();

    let env = std::env::var("NODE_ENV")
        .or_else(|_| std::env::var("APP_ENV"))
        .unwrap_or_else(|_| "development".to_string())
        .trim()
        .to_ascii_lowercase();
    let is_production = env == "production";

    let jwt_secret = std::env::var("JWT_SECRET").unwrap_or_default().trim().to_string();
    let insecure = ["our-little-world-dev-secret", "ubah-secret-ini-menjadi-acak-dan-panjang"]
        .iter()
        .any(|s| *s == jwt_secret);
    if jwt_secret.is_empty() {
        if is_production {
            panic!("JWT_SECRET wajib diisi di produksi. Generate 32+ karakter acak.");
        }
        tracing::warn!("JWT_SECRET belum diatur; memakai nilai dev. Jangan dipakai di produksi.");
    } else if insecure || jwt_secret.chars().count() < 32 {
        if is_production {
            panic!("JWT_SECRET terlalu pendek/umum. Gunakan minimal 32 karakter acak.");
        }
        tracing::warn!("JWT_SECRET terlalu pendek/umum. Gunakan minimal 32 karakter acak.");
    }
    let jwt_secret = if jwt_secret.is_empty() {
        "dev-only-insecure-secret-do-not-use-in-production".to_string()
    } else {
        jwt_secret
    };

    let origins = std::env::var("CLIENT_ORIGIN")
        .unwrap_or_else(|_| "http://localhost:5173".to_string())
        .split(',')
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let log_level = std::env::var("LOG_LEVEL")
        .unwrap_or_else(|_| {
            if is_production { "INFO".to_string() } else { "DEBUG".to_string() }
        })
        .to_uppercase();

    let port = as_int(std::env::var("PORT").ok().as_deref(), 4000).clamp(1, 65535) as u16;
    let db_pool_min = as_int(std::env::var("DB_POOL_MIN").ok().as_deref(), 1).clamp(0, 10) as u32;
    let db_pool_max = as_int(std::env::var("DB_POOL_MAX").ok().as_deref(), 5).clamp(2, 20) as u32;

    Settings {
        env,
        is_production,
        port,
        jwt_secret,
        jwt_expires_minutes: as_int(std::env::var("JWT_EXPIRES_MINUTES").ok().as_deref(), 7 * 24 * 60).max(5),
        database_url: std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| {
                "postgresql://postgres:postgres@localhost:5432/our_little_world".to_string()
            })
            .trim()
            .to_string(),
        db_pool_min,
        db_pool_max,
        client_origins: origins,
        log_level,
        serve_client_dist: if std::env::var("SERVE_CLIENT").is_ok() {
            as_bool(std::env::var("SERVE_CLIENT").ok().as_deref())
        } else {
            true
        },
        dist_dir: {
            let dir = std::env::var("DIST_DIR").unwrap_or_else(|_| "client/dist".to_string());
            let mut p = PathBuf::from(&dir);
            // Jalankan dari root repo (client/dist) maupun dari server-rust (../client/dist).
            if !p.is_dir() {
                let alt = PathBuf::from("..").join(&p);
                if alt.is_dir() {
                    p = alt;
                }
            }
            if p.is_dir() { Some(p) } else { None }
        },
        timezone_name: std::env::var("TIMEZONE")
            .unwrap_or_else(|_| "Asia/Jakarta".to_string())
            .trim()
            .to_string(),
    }
}

/// Zona waktu aplikasi (dan fallback UTC+7 bila nama tidak dikenali).
pub fn app_tz() -> Tz {
    static TZ: OnceLock<Tz> = OnceLock::new();
    *TZ.get_or_init(|| {
        let s = std::env::var("TIMEZONE").unwrap_or_else(|_| "Asia/Jakarta".to_string());
        s.parse::<Tz>().unwrap_or(Tz::Etc__GMTPlus7)
    })
}

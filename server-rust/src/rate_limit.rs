//! Rate limiter memori dengan jendela tetap (fixed window) — setara middleware Python.
//! Akses dari satu thread async (tokio) → cukup Mutex.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::http::HeaderMap;

use crate::error::AppError;

struct Window {
    count: u32,
    reset_at: Instant,
}

#[derive(Clone)]
pub struct Limiter {
    inner: std::sync::Arc<Mutex<LimiterState>>,
}

struct LimiterState {
    windows: HashMap<String, Window>,
    window_seconds: u64,
    max_requests: u32,
    max_entries: usize,
}

impl Limiter {
    pub fn new(window_seconds: u64, max_requests: u32, max_entries: usize) -> Self {
        Self {
            inner: std::sync::Arc::new(Mutex::new(LimiterState {
                windows: HashMap::new(),
                window_seconds,
                max_requests,
                max_entries,
            })),
        }
    }

    /// Catat hit; lempar AppError::RateLimit bila melewati batas.
    pub fn hit(&self, key: &str) -> Result<(), AppError> {
        let mut state = self.inner.lock().unwrap();
        let now = Instant::now();
        let window_seconds = state.window_seconds;
        let max_requests = state.max_requests;
        let max_entries = state.max_entries;

        if state.windows.len() > max_entries {
            state.windows.retain(|_, w| w.reset_at > now);
        }
        while state.windows.len() > max_entries {
            // buang entri terlama
            if let Some(oldest) = state.windows.iter().min_by_key(|(_, w)| w.reset_at).map(|(k, _)| k.clone()) {
                state.windows.remove(&oldest);
            } else {
                break;
            }
        }

        let entry = state.windows.entry(key.to_string()).or_insert_with(|| Window {
            count: 0,
            reset_at: now + Duration::from_secs(window_seconds),
        });

        if entry.reset_at <= now {
            *entry = Window { count: 0, reset_at: now + Duration::from_secs(window_seconds) };
        }

        entry.count += 1;
        if entry.count > max_requests {
            let retry = entry.reset_at.saturating_duration_since(now).as_secs().max(1);
            return Err(AppError::RateLimit {
                message: "Terlalu banyak percobaan. Coba lagi beberapa saat lagi.".to_string(),
                retry_after: retry,
            });
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct RateLimiters {
    pub login: Limiter,
    pub register: Limiter,
    pub upload: Limiter,
}

impl Default for RateLimiters {
    fn default() -> Self {
        Self {
            login: Limiter::new(15 * 60, 10, 10_000),
            register: Limiter::new(60 * 60, 10, 10_000),
            upload: Limiter::new(10 * 60, 40, 10_000),
        }
    }
}

/// Ambil IP klien dengan menghormati header proxy tepercaya.
pub fn client_ip(headers: &HeaderMap) -> String {
    if let Some(fwd) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
        if let Some(first) = fwd.split(',').next() {
            let t = first.trim();
            if !t.is_empty() {
                return t.to_string();
            }
        }
    }
    if let Some(real) = headers.get("x-real-ip").and_then(|v| v.to_str().ok()) {
        let t = real.trim();
        if !t.is_empty() {
            return t.to_string();
        }
    }
    "unknown".to_string()
}

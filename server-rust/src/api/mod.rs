//! Helper kecil yang dipakai banyak router + deklarasi sub-modul API.

pub mod activities;
pub mod auth;
pub mod daily_question;
pub mod dashboard;
pub mod health;
pub mod important_dates;
pub mod letters;
pub mod memories;
pub mod open_when;
pub mod profile;
pub mod shared;
pub mod songs;
pub mod surprises;

use base64::Engine;
use chrono::{DateTime, Utc};

use crate::dates::format_datetime_for_client;

/// Format timestamp dari DB (DateTime<Utc>) ala `Date.toISOString()`.
pub fn ts(value: DateTime<Utc>) -> String {
    format_datetime_for_client(&value)
}

/// Waktu sekarang dalam format ISO ala JS (untuk kolom teks `done_at`).
pub fn now_iso_utc() -> String {
    ts(Utc::now())
}

/// Ambil nilai kolom timestamp (Option<DateTime<Utc>>) → string | None.
pub fn opt_ts(value: Option<DateTime<Utc>>) -> Option<String> {
    value.map(|v| ts(v))
}

/// Ambil TEXT nullable → Option<String>.
pub fn opt_text(value: Option<String>) -> Option<String> {
    value
}

// ------------------------------------------------------------------- Gambar

/// Dekode data URL `data:mime;base64,...` → (mime, bytes). None bila invalid.
pub fn image_payload(data_url: &str) -> Option<(String, Vec<u8>)> {
    let data_url = data_url.trim();
    let rest = data_url.strip_prefix("data:")?;
    let (mime, b64) = rest.split_once(';')?;
    let b64 = b64.strip_prefix("base64,")?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64.trim()).ok()?;
    if bytes.is_empty() {
        return None;
    }
    let mime = mime.to_lowercase();
    if !mime.starts_with("image/") {
        return None;
    }
    Some((mime, bytes))
}

/// Validasi data URL gambar.
pub fn is_valid_image_data_url(data_url: &str) -> bool {
    image_payload(data_url).is_some()
}

// ------------------------------------------------------------- Build JSON row

/// Bangun JSON object dari satu baris postgres.
///
/// PgRow SQLx tidak mengekspos nilai generik dengan mudah, jadi router memakai
/// pola: query dengan tipe eksplisit (tuple) lalu panggil `row_to_obj` dengan
/// nama kolom dan nilai yang sudah diambil. Untuk daftar panjang kolom, dipakai
/// query per-entity dengan `sqlx::query_as` ke struct pembawa `serde::Serialize`.
#[allow(dead_code)]
pub fn row_to_obj(columns: &[(&str, serde_json::Value)]) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for (name, value) in columns {
        map.insert(name.to_string(), value.clone());
    }
    serde_json::Value::Object(map)
}

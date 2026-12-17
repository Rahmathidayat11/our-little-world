//! Utilitas tanggal: "hari ini" mengikuti zona waktu aplikasi (TIMEZONE).

use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Tz;

use crate::config::app_tz;

/// Tanggal lokal hari ini dalam format YYYY-MM-DD (mengikuti TIMEZONE aplikasi).
pub fn today_iso() -> String {
    chrono::Utc::now().with_timezone(&app_tz()).date_naive().to_string()
}

fn parse_date(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value.trim().get(..10)?, "%Y-%m-%d").ok()
}

/// Validasi tanggal YYYY-MM-DD; mengembalikan normalisasi (10 karakter pertama).
pub fn validate_iso_date(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    parse_date(value).map(|d| d.to_string())
}

/// Tampilkan TIMESTAMPTZ ala `Date.toISOString()` (UTC, milidetik, huruf Z).
pub fn format_datetime_for_client(value: &DateTime<Utc>) -> String {
    value
        .with_timezone(&chrono::Utc)
        .format("%Y-%m-%dT%H:%M:%S%.3fZ")
        .to_string()
}

/// Hash deterministik sederhana untuk memilih pertanyaan harian (identik dengan versi Python/Node).
pub fn question_slot(date_str: &str) -> usize {
    let mut value: u64 = 0;
    for ch in date_str.chars() {
        value = (value * 31 + ch as u64) % 100_000;
    }
    value as usize
}

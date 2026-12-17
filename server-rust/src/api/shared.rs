//! Fungsi data bersama: pengguna, pasangan, dashboard, pertanyaan.
//! Setara `server-python/app/repo/shared.py` + `repo/queries.py`.

use sqlx::Row;

use crate::db;
use crate::dates::{format_datetime_for_client, today_iso};
use crate::error::{AppError, ApiResult};
use crate::questions::question_for_date;
use crate::security::{generate_couple_code, normalize_couple_code};

/// Ubah nilai timestamp postgres menjadi string ISO ala `Date.toISOString()`.
fn ts(value: chrono::DateTime<chrono::Utc>) -> String {
    format_datetime_for_client(&value)
}

/// Ambil nilai kolom timestamp (Option<DateTime<Utc>>) → string | None.
fn opt_ts(value: Option<chrono::DateTime<chrono::Utc>>) -> Option<String> {
    value.map(|v| ts(v))
}

/// Bangun JSON pengguna publik (tanpa avatar base64).
fn public_user_json(
    id: i64,
    username: String,
    display_name: String,
    bio: Option<String>,
    created_at: chrono::DateTime<chrono::Utc>,
    has_avatar: bool,
) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "username": username,
        "display_name": display_name,
        "bio": bio,
        "created_at": ts(created_at),
        "has_avatar": has_avatar,
    })
}

/// Ambil user oleh username (case-insensitive), lengkap dengan password_hash.
pub async fn user_by_username(username: &str) -> ApiResult<Option<(i64, Option<i64>, String, String, String, Option<String>, Option<String>, chrono::DateTime<chrono::Utc>)>> {
    let pool = db::get_pool().await?;
    let row = sqlx::query(
        "SELECT id, couple_id, username, password_hash, display_name, bio, avatar, created_at \
         FROM users WHERE lower(username) = lower($1) LIMIT 1",
    )
    .bind(username.to_string())
    .fetch_optional(pool)
    .await
    ?;

    match row {
        Some(r) => Ok(Some((
            r.try_get::<i64, _>("id")?,
            r.try_get::<Option<i64>, _>("couple_id")?,
            r.try_get::<String, _>("username")?,
            r.try_get::<String, _>("password_hash")?,
            r.try_get::<String, _>("display_name")?,
            r.try_get::<Option<String>, _>("bio")?,
            r.try_get::<Option<String>, _>("avatar")?,
            r.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at")?,
        ))),
        None => Ok(None),
    }
}

/// JSON pengguna publik berdasarkan id.
pub async fn public_user_json_by_id(user_id: i64) -> ApiResult<Option<serde_json::Value>> {
    let pool = db::get_pool().await?;
    let row = sqlx::query(
        "SELECT id, username, display_name, bio, created_at, \
         (avatar IS NOT NULL AND avatar <> '') AS has_avatar \
         FROM users WHERE id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
    ?;

    let Some(r) = row else { return Ok(None) };
    Ok(Some(public_user_json(
        r.try_get::<i64, _>("id")?,
        r.try_get::<String, _>("username")?,
        r.try_get::<String, _>("display_name")?,
        r.try_get::<Option<String>, _>("bio")?,
        r.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at")?,
        r.try_get::<bool, _>("has_avatar")?,
    )))
}

/// Semua pengguna dalam satu pasangan (urutan created_at, id).
pub async fn users_in_couple_json(couple_id: i64) -> ApiResult<Vec<serde_json::Value>> {
    let pool = db::get_pool().await?;
    let rows = sqlx::query(
        "SELECT id, username, display_name, bio, created_at, \
         (avatar IS NOT NULL AND avatar <> '') AS has_avatar \
         FROM users WHERE couple_id = $1 ORDER BY created_at ASC, id ASC",
    )
    .bind(couple_id)
    .fetch_all(pool)
    .await
    ?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        out.push(public_user_json(
            r.try_get::<i64, _>("id")?,
            r.try_get::<String, _>("username")?,
            r.try_get::<String, _>("display_name")?,
            r.try_get::<Option<String>, _>("bio")?,
            r.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at")?,
            r.try_get::<bool, _>("has_avatar")?,
        ));
    }
    Ok(out)
}

/// Jumlah anggota pasangan.
pub async fn couple_member_count(couple_id: i64) -> ApiResult<i64> {
    let pool = db::get_pool().await?;
    let count = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users WHERE couple_id = $1")
        .bind(couple_id)
        .fetch_one(pool)
        .await
        ?;
    Ok(count)
}

/// Cari pasangan berdasarkan kode → id.
pub async fn couple_by_code(code: &str) -> ApiResult<Option<i64>> {
    let pool = db::get_pool().await?;
    let id = sqlx::query_scalar::<_, i64>("SELECT id FROM couples WHERE code = $1")
        .bind(normalize_couple_code(code))
        .fetch_optional(pool)
        .await
        ?;
    Ok(id)
}

/// Buat pasangan + user pertama dalam satu transaksi (dipakai bootstrap).
pub async fn create_couple_with_user(
    username: &str,
    password_hash: &str,
    display_name: &str,
) -> ApiResult<(i64, i64, String)> {
    let pool = db::get_pool().await?;

    for _ in 0..5 {
        let code = generate_couple_code();
        let mut txn = pool.begin().await?;
        let couple_id = sqlx::query_scalar::<_, i64>("INSERT INTO couples (code) VALUES ($1) RETURNING id")
            .bind(&code)
            .fetch_one(&mut *txn)
            .await;
        let couple_id = match couple_id {
            Ok(id) => id,
            Err(e) => {
                if sqlx_is_unique_violation(&e) {
                    continue;
                }
                return Err(AppError::from(e));
            }
        };
        let user_id = sqlx::query_scalar::<_, i64>(
            "INSERT INTO users (couple_id, username, password_hash, display_name) \
             VALUES ($1, $2, $3, $4) RETURNING id",
        )
        .bind(couple_id)
        .bind(username.to_string())
        .bind(password_hash.to_string())
        .bind(display_name.to_string())
        .fetch_one(&mut *txn)
        .await;
        let user_id = match user_id {
            Ok(id) => id,
            Err(e) => {
                if sqlx_is_unique_violation(&e) {
                    let _ = txn.rollback().await;
                    return Err(AppError::conflict("Username sudah terdaftar."));
                }
                return Err(AppError::from(e));
            }
        };
        txn.commit().await?;
        return Ok((couple_id, user_id, code));
    }

    Err(AppError::Internal("Gagal membuat kode pasangan unik.".to_string()))
}

fn sqlx_is_unique_violation(e: &sqlx::Error) -> bool {
    matches!(e, sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505"))
}

// ------------------------------------------------------------------- Dashboard

/// Data ringkasan dashboard — persis `fetch_dashboard` Python.
pub async fn fetch_dashboard_json(couple_id: i64) -> ApiResult<serde_json::Value> {
    let pool = db::get_pool().await?;
    let today = today_iso();

    let counts = sqlx::query(
        "SELECT \
           (SELECT COUNT(*) FROM memories WHERE couple_id = $1) AS memories, \
           (SELECT COUNT(*) FROM letters WHERE couple_id = $1) AS letters, \
           (SELECT COUNT(*) FROM open_when WHERE couple_id = $1) AS open_when, \
           (SELECT COUNT(*) FROM activities WHERE couple_id = $1) AS activities, \
           (SELECT COUNT(*) FROM activities WHERE done = 1 AND couple_id = $1) AS activities_done, \
           (SELECT COUNT(*) FROM important_dates WHERE couple_id = $1) AS important_dates, \
           (SELECT COUNT(*) FROM surprises WHERE couple_id = $1) AS surprises",
    )
    .bind(couple_id)
    .fetch_one(pool)
    .await
    ?;

    let counts_json = serde_json::json!({
        "memories": counts.try_get::<i64, _>("memories")?,
        "letters": counts.try_get::<i64, _>("letters")?,
        "open_when": counts.try_get::<i64, _>("open_when")?,
        "activities": counts.try_get::<i64, _>("activities")?,
        "activities_done": counts.try_get::<i64, _>("activities_done")?,
        "important_dates": counts.try_get::<i64, _>("important_dates")?,
        "surprises": counts.try_get::<i64, _>("surprises")?,
    });

    let upcoming_surprises = sqlx::query(
        "SELECT id, title, reveal_date FROM surprises \
         WHERE reveal_date >= $1 AND couple_id = $2 ORDER BY reveal_date ASC LIMIT 5",
    )
    .bind(&today)
    .bind(couple_id)
    .fetch_all(pool)
    .await
    ?;
    let upcoming_surprises: Vec<serde_json::Value> = upcoming_surprises
        .iter()
        .map(|r| {
            serde_json::json!({
                "id": r.try_get::<i64, _>("id").unwrap_or(0),
                "title": r.try_get::<String, _>("title").unwrap_or_default(),
                "reveal_date": r.try_get::<String, _>("reveal_date").unwrap_or_default(),
            })
        })
        .collect();

    let upcoming_dates = sqlx::query(
        "SELECT id, title, \"date\", type FROM important_dates \
         WHERE couple_id = $1 ORDER BY \"date\" ASC LIMIT 5",
    )
    .bind(couple_id)
    .fetch_all(pool)
    .await
    ?;
    let upcoming_dates: Vec<serde_json::Value> = upcoming_dates
        .iter()
        .map(|r| {
            serde_json::json!({
                "id": r.try_get::<i64, _>("id").unwrap_or(0),
                "title": r.try_get::<String, _>("title").unwrap_or_default(),
                "date": r.try_get::<String, _>("date").unwrap_or_default(),
                "type": r.try_get::<String, _>("type").unwrap_or_default(),
            })
        })
        .collect();

    let recent_memories = sqlx::query(
        "SELECT id, title, memory_date, \
         (photo IS NOT NULL AND photo <> '') AS has_photo \
         FROM memories WHERE couple_id = $1 \
         ORDER BY COALESCE(NULLIF(memory_date, '')::date, created_at::date) DESC LIMIT 4",
    )
    .bind(couple_id)
    .fetch_all(pool)
    .await
    ?;
    let recent_memories: Vec<serde_json::Value> = recent_memories
        .iter()
        .map(|r| {
            serde_json::json!({
                "id": r.try_get::<i64, _>("id").unwrap_or(0),
                "title": r.try_get::<String, _>("title").unwrap_or_default(),
                "memory_date": r.try_get::<Option<String>, _>("memory_date").unwrap_or(None),
                "has_photo": r.try_get::<bool, _>("has_photo").unwrap_or(false),
            })
        })
        .collect();

    let partners_rows = sqlx::query(
        "SELECT id, display_name, (avatar IS NOT NULL AND avatar <> '') AS has_avatar \
         FROM users WHERE couple_id = $1 ORDER BY created_at ASC, id ASC",
    )
    .bind(couple_id)
    .fetch_all(pool)
    .await
    ?;
    let partners: Vec<serde_json::Value> = partners_rows
        .iter()
        .map(|r| {
            serde_json::json!({
                "id": r.try_get::<i64, _>("id").unwrap_or(0),
                "display_name": r.try_get::<String, _>("display_name").unwrap_or_default(),
                "has_avatar": r.try_get::<bool, _>("has_avatar").unwrap_or(false),
            })
        })
        .collect();

    Ok(serde_json::json!({
        "counts": counts_json,
        "upcomingSurprises": upcoming_surprises,
        "upcomingDates": upcoming_dates,
        "recentMemories": recent_memories,
        "partners": partners,
        "today": today,
    }))
}

// ------------------------------------------------------------- Daily Question

/// Ambil/buat pertanyaan untuk (pasangan, tanggal) — `ON CONFLICT` aman.
/// Mengembalikan JSON {id, question, question_date, created_at}.
pub async fn get_or_create_question(couple_id: i64, date_str: &str) -> ApiResult<serde_json::Value> {
    let pool = db::get_pool().await?;
    let row = sqlx::query(
        "INSERT INTO daily_questions (couple_id, question, question_date) \
         VALUES ($1, $2, $3) \
         ON CONFLICT (couple_id, question_date) \
         DO UPDATE SET question = daily_questions.question \
         RETURNING id, couple_id, question, question_date, created_at",
    )
    .bind(couple_id)
    .bind(question_for_date(date_str).to_string())
    .bind(date_str.to_string())
    .fetch_one(pool)
    .await
    ?;

    Ok(serde_json::json!({
        "id": row.try_get::<i64, _>("id")?,
        "question": row.try_get::<String, _>("question")?,
        "question_date": row.try_get::<String, _>("question_date")?,
        "created_at": ts(row.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at")?),
    }))
}

/// Jawaban untuk satu pertanyaan (dalam pasangan) — dengan author.
pub async fn answers_for_question(
    question_id: i64,
    couple_id: i64,
) -> ApiResult<Vec<serde_json::Value>> {
    let pool = db::get_pool().await?;
    let rows = sqlx::query(
        "SELECT a.id, a.question_id, a.user_id, a.answer, a.created_at, a.updated_at, \
                u.display_name AS author_name, \
                (u.avatar IS NOT NULL AND u.avatar <> '') AS author_has_avatar \
         FROM daily_answers a \
         JOIN users u ON u.id = a.user_id \
         WHERE a.question_id = $1 AND a.couple_id = $2 \
         ORDER BY a.updated_at ASC",
    )
    .bind(question_id)
    .bind(couple_id)
    .fetch_all(pool)
    .await
    ?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        out.push(serde_json::json!({
            "id": r.try_get::<i64, _>("id")?,
            "question_id": r.try_get::<i64, _>("question_id")?,
            "user_id": r.try_get::<i64, _>("user_id")?,
            "answer": r.try_get::<String, _>("answer")?,
            "created_at": ts(r.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at")?),
            "updated_at": ts(r.try_get::<chrono::DateTime<chrono::Utc>, _>("updated_at")?),
            "author_name": r.try_get::<String, _>("author_name")?,
            "author_has_avatar": r.try_get::<bool, _>("author_has_avatar")?,
        }));
    }
    Ok(out)
}

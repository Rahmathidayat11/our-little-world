//! Database pool (SQLx) + inisialisasi skema. Setara `server-python/app/db/*`.

use std::sync::OnceLock;

use sqlx::postgres::{PgPool, PgPoolOptions};
use tokio::time::{sleep, Duration};

use crate::config::{load_settings, Settings};
use crate::error::AppError;

static SETTINGS: OnceLock<Settings> = OnceLock::new();

/// Settings di-cache sekali (pembacaan env + .env terjadi di sini).
pub fn settings() -> &'static Settings {
    SETTINGS.get_or_init(load_settings)
}

static POOL: OnceLock<PgPool> = OnceLock::new();

/// Ambil pool; buat dengan retry bila database belum siap (cold start tier gratis).
pub async fn get_pool() -> Result<&'static PgPool, AppError> {
    if let Some(pool) = POOL.get() {
        return Ok(pool);
    }

    let s = settings();
    let mut attempt = 1;
    let max_attempts = 5;
    loop {
        let options = PgPoolOptions::new()
            .min_connections(s.db_pool_min)
            .max_connections(s.db_pool_max)
            .acquire_timeout(Duration::from_secs(15));
        match options.connect(&s.database_url).await {
            Ok(pool) => {
                tracing::info!(
                    "Pool database siap (min={}, max={})",
                    s.db_pool_min,
                    s.db_pool_max
                );
                let _ = POOL.set(pool);
                return Ok(POOL.get().expect("pool tersimpan"));
            }
            Err(e) => {
                let delay = Duration::from_secs((2_u64).pow(attempt - 1).min(8));
                tracing::warn!(
                    "Koneksi database gagal (percobaan {attempt}/{max_attempts}): {e}. Coba lagi dalam {}s.",
                    delay.as_secs()
                );
                if attempt >= max_attempts {
                    return Err(AppError::Internal(format!(
                        "Tidak dapat terhubung ke database setelah {max_attempts} percobaan: {e}"
                    )));
                }
                attempt += 1;
                sleep(delay).await;
            }
        }
    }
}

/// Skema idempoten — persis `SCHEMA_SQL` + `EXTRA_DDL` dari Python.
const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS couples (
  id         BIGSERIAL PRIMARY KEY,
  code       TEXT NOT NULL UNIQUE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS users (
  id            BIGSERIAL PRIMARY KEY,
  couple_id     BIGINT REFERENCES couples(id) ON DELETE CASCADE,
  username      TEXT NOT NULL UNIQUE,
  password_hash TEXT NOT NULL,
  display_name  TEXT NOT NULL,
  avatar        TEXT,
  bio           TEXT,
  created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS memories (
  id          BIGSERIAL PRIMARY KEY,
  couple_id   BIGINT REFERENCES couples(id) ON DELETE CASCADE,
  user_id     BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  title       TEXT NOT NULL,
  memory_date TEXT,
  description TEXT,
  photo       TEXT,
  created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS letters (
  id         BIGSERIAL PRIMARY KEY,
  couple_id  BIGINT REFERENCES couples(id) ON DELETE CASCADE,
  user_id    BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  title      TEXT NOT NULL,
  recipient  TEXT,
  content    TEXT NOT NULL,
  favorite   INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS open_when (
  id         BIGSERIAL PRIMARY KEY,
  couple_id  BIGINT REFERENCES couples(id) ON DELETE CASCADE,
  user_id    BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  category   TEXT NOT NULL,
  title      TEXT NOT NULL,
  content    TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS daily_questions (
  id            BIGSERIAL PRIMARY KEY,
  question      TEXT NOT NULL,
  question_date TEXT NOT NULL UNIQUE,
  created_by    BIGINT REFERENCES users(id) ON DELETE SET NULL,
  created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS daily_answers (
  id          BIGSERIAL PRIMARY KEY,
  couple_id   BIGINT REFERENCES couples(id) ON DELETE CASCADE,
  question_id BIGINT NOT NULL REFERENCES daily_questions(id) ON DELETE CASCADE,
  user_id     BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  answer      TEXT NOT NULL,
  created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (question_id, user_id)
);
CREATE TABLE IF NOT EXISTS activities (
  id          BIGSERIAL PRIMARY KEY,
  couple_id   BIGINT REFERENCES couples(id) ON DELETE CASCADE,
  user_id     BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  title       TEXT NOT NULL,
  description TEXT,
  done        INTEGER NOT NULL DEFAULT 0,
  done_by     BIGINT REFERENCES users(id) ON DELETE SET NULL,
  done_at     TEXT,
  created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS important_dates (
  id         BIGSERIAL PRIMARY KEY,
  couple_id  BIGINT REFERENCES couples(id) ON DELETE CASCADE,
  user_id    BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  title      TEXT NOT NULL,
  date       TEXT NOT NULL,
  type       TEXT NOT NULL DEFAULT 'lainnya',
  recurring  INTEGER NOT NULL DEFAULT 1,
  note       TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS surprises (
  id          BIGSERIAL PRIMARY KEY,
  couple_id   BIGINT REFERENCES couples(id) ON DELETE CASCADE,
  user_id     BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  title       TEXT NOT NULL,
  content     TEXT NOT NULL,
  reveal_date TEXT NOT NULL,
  created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS songs (
  id         BIGSERIAL PRIMARY KEY,
  couple_id  BIGINT REFERENCES couples(id) ON DELETE CASCADE,
  user_id    BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  title      TEXT NOT NULL,
  artist     TEXT,
  url        TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_users_couple      ON users (couple_id);
CREATE INDEX IF NOT EXISTS idx_memories_couple   ON memories (couple_id);
CREATE INDEX IF NOT EXISTS idx_letters_couple    ON letters (couple_id);
CREATE INDEX IF NOT EXISTS idx_open_when_couple  ON open_when (couple_id);
CREATE INDEX IF NOT EXISTS idx_answers_couple    ON daily_answers (couple_id);
CREATE INDEX IF NOT EXISTS idx_activities_couple ON activities (couple_id);
CREATE INDEX IF NOT EXISTS idx_dates_couple      ON important_dates (couple_id);
CREATE INDEX IF NOT EXISTS idx_surprises_couple  ON surprises (couple_id);
CREATE INDEX IF NOT EXISTS idx_songs_couple      ON songs (couple_id);
"#;

const EXTRA_DDL: &str = r#"
ALTER TABLE daily_questions ADD COLUMN IF NOT EXISTS couple_id BIGINT
  REFERENCES couples(id) ON DELETE CASCADE;
ALTER TABLE daily_questions DROP CONSTRAINT IF EXISTS daily_questions_question_date_key;

CREATE UNIQUE INDEX IF NOT EXISTS uq_questions_couple_date
  ON daily_questions (couple_id, question_date);

ALTER TABLE users ALTER COLUMN password_hash TYPE TEXT;

CREATE UNIQUE INDEX IF NOT EXISTS uq_users_username_lower
  ON users (lower(username));

-- Migrasi tipe: database lama (buatan backend Python) memakai INTEGER/int4,
-- sedangkan aplikasi mendekode ID sebagai i64. Selaraskan ke BIGINT.
ALTER TABLE couples          ALTER COLUMN id TYPE BIGINT;
ALTER TABLE users            ALTER COLUMN id TYPE BIGINT,
                             ALTER COLUMN couple_id TYPE BIGINT;
ALTER TABLE memories         ALTER COLUMN id TYPE BIGINT,
                             ALTER COLUMN couple_id TYPE BIGINT,
                             ALTER COLUMN user_id TYPE BIGINT;
ALTER TABLE letters          ALTER COLUMN id TYPE BIGINT,
                             ALTER COLUMN couple_id TYPE BIGINT,
                             ALTER COLUMN user_id TYPE BIGINT;
ALTER TABLE open_when        ALTER COLUMN id TYPE BIGINT,
                             ALTER COLUMN couple_id TYPE BIGINT,
                             ALTER COLUMN user_id TYPE BIGINT;
ALTER TABLE daily_questions  ALTER COLUMN id TYPE BIGINT,
                             ALTER COLUMN created_by TYPE BIGINT;
ALTER TABLE daily_answers    ALTER COLUMN id TYPE BIGINT,
                             ALTER COLUMN couple_id TYPE BIGINT,
                             ALTER COLUMN question_id TYPE BIGINT,
                             ALTER COLUMN user_id TYPE BIGINT;
ALTER TABLE activities       ALTER COLUMN id TYPE BIGINT,
                             ALTER COLUMN couple_id TYPE BIGINT,
                             ALTER COLUMN user_id TYPE BIGINT,
                             ALTER COLUMN done_by TYPE BIGINT;
ALTER TABLE important_dates  ALTER COLUMN id TYPE BIGINT,
                             ALTER COLUMN couple_id TYPE BIGINT,
                             ALTER COLUMN user_id TYPE BIGINT;
ALTER TABLE surprises        ALTER COLUMN id TYPE BIGINT,
                             ALTER COLUMN couple_id TYPE BIGINT,
                             ALTER COLUMN user_id TYPE BIGINT;
ALTER TABLE songs            ALTER COLUMN id TYPE BIGINT,
                             ALTER COLUMN couple_id TYPE BIGINT,
                             ALTER COLUMN user_id TYPE BIGINT;

ALTER SEQUENCE IF EXISTS couples_id_seq          AS BIGINT;
ALTER SEQUENCE IF EXISTS users_id_seq            AS BIGINT;
ALTER SEQUENCE IF EXISTS memories_id_seq         AS BIGINT;
ALTER SEQUENCE IF EXISTS letters_id_seq          AS BIGINT;
ALTER SEQUENCE IF EXISTS open_when_id_seq        AS BIGINT;
ALTER SEQUENCE IF EXISTS daily_questions_id_seq  AS BIGINT;
ALTER SEQUENCE IF EXISTS daily_answers_id_seq    AS BIGINT;
ALTER SEQUENCE IF EXISTS activities_id_seq       AS BIGINT;
ALTER SEQUENCE IF EXISTS important_dates_id_seq  AS BIGINT;
ALTER SEQUENCE IF EXISTS surprises_id_seq        AS BIGINT;
ALTER SEQUENCE IF EXISTS songs_id_seq            AS BIGINT;
"#;

pub async fn init_schema() -> Result<(), AppError> {
    let pool = get_pool().await?;
    let mut txn = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(741_852_963_i64)
        .execute(&mut *txn)
        .await
        ?;
    sqlx::raw_sql(SCHEMA_SQL)
        .execute(&mut *txn)
        .await
        ?;
    sqlx::raw_sql(EXTRA_DDL)
        .execute(&mut *txn)
        .await
        ?;
    txn.commit().await?;
    tracing::info!("Skema database siap.");
    Ok(())
}

/// Cek koneksi database (dipakai endpoint /ready).
pub async fn db_healthy() -> bool {
    match get_pool().await {
        Ok(pool) => sqlx::query("SELECT 1").fetch_one(pool).await.is_ok(),
        Err(_) => false,
    }
}

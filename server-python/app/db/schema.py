"""Inisialisasi & migrasi skema database.

`SCHEMA_SQL` di bawah adalah sumber tunggal skema. Seluruh perintah bersifat
idempoten (`IF NOT EXISTS`), sehingga aman dijalankan setiap kali server mulai
tanpa langkah migrasi manual.
"""

from __future__ import annotations

import logging

from .pool import get_pool

logger = logging.getLogger("olw.db.schema")

SCHEMA_SQL = """
CREATE TABLE IF NOT EXISTS couples (
  id         SERIAL PRIMARY KEY,
  code       TEXT NOT NULL UNIQUE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS users (
  id            SERIAL PRIMARY KEY,
  couple_id     INTEGER REFERENCES couples(id) ON DELETE CASCADE,
  username      TEXT NOT NULL UNIQUE,
  password_hash TEXT NOT NULL,
  display_name  TEXT NOT NULL,
  avatar        TEXT,
  bio           TEXT,
  created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS memories (
  id          SERIAL PRIMARY KEY,
  couple_id   INTEGER REFERENCES couples(id) ON DELETE CASCADE,
  user_id     INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  title       TEXT NOT NULL,
  memory_date TEXT,
  description TEXT,
  photo       TEXT,
  created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS letters (
  id         SERIAL PRIMARY KEY,
  couple_id  INTEGER REFERENCES couples(id) ON DELETE CASCADE,
  user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  title      TEXT NOT NULL,
  recipient  TEXT,
  content    TEXT NOT NULL,
  favorite   INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS open_when (
  id         SERIAL PRIMARY KEY,
  couple_id  INTEGER REFERENCES couples(id) ON DELETE CASCADE,
  user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  category   TEXT NOT NULL,
  title      TEXT NOT NULL,
  content    TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS daily_questions (
  id            SERIAL PRIMARY KEY,
  question      TEXT NOT NULL,
  question_date TEXT NOT NULL UNIQUE,
  created_by    INTEGER REFERENCES users(id) ON DELETE SET NULL,
  created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS daily_answers (
  id          SERIAL PRIMARY KEY,
  couple_id   INTEGER REFERENCES couples(id) ON DELETE CASCADE,
  question_id INTEGER NOT NULL REFERENCES daily_questions(id) ON DELETE CASCADE,
  user_id     INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  answer      TEXT NOT NULL,
  created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (question_id, user_id)
);

CREATE TABLE IF NOT EXISTS activities (
  id          SERIAL PRIMARY KEY,
  couple_id   INTEGER REFERENCES couples(id) ON DELETE CASCADE,
  user_id     INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  title       TEXT NOT NULL,
  description TEXT,
  done        INTEGER NOT NULL DEFAULT 0,
  done_by     INTEGER REFERENCES users(id) ON DELETE SET NULL,
  done_at     TEXT,
  created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS important_dates (
  id         SERIAL PRIMARY KEY,
  couple_id  INTEGER REFERENCES couples(id) ON DELETE CASCADE,
  user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  title      TEXT NOT NULL,
  date       TEXT NOT NULL,
  type       TEXT NOT NULL DEFAULT 'lainnya',
  recurring  INTEGER NOT NULL DEFAULT 1,
  note       TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS surprises (
  id          SERIAL PRIMARY KEY,
  couple_id   INTEGER REFERENCES couples(id) ON DELETE CASCADE,
  user_id     INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  title       TEXT NOT NULL,
  content     TEXT NOT NULL,
  reveal_date TEXT NOT NULL,
  created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS songs (
  id         SERIAL PRIMARY KEY,
  couple_id  INTEGER REFERENCES couples(id) ON DELETE CASCADE,
  user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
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
"""

# DDL idempoten tambahan milik backend Python. Semuanya IF NOT EXISTS sehingga
# aman dijalankan berulang pada database yang sudah berisi data.
EXTRA_DDL = """
-- Pertanyaan harian kini unik per pasangan (dulu global).
ALTER TABLE daily_questions ADD COLUMN IF NOT EXISTS couple_id INTEGER
  REFERENCES couples(id) ON DELETE CASCADE;
ALTER TABLE daily_questions DROP CONSTRAINT IF EXISTS daily_questions_question_date_key;

CREATE UNIQUE INDEX IF NOT EXISTS uq_questions_couple_date
  ON daily_questions (couple_id, question_date);

-- Penyimpanan hash sandi mendukung Argon2id & bcrypt.
ALTER TABLE users ALTER COLUMN password_hash TYPE TEXT;

CREATE UNIQUE INDEX IF NOT EXISTS uq_users_username_lower
  ON users (lower(username));
"""


async def init_schema() -> None:
    """Buat/perbarui seluruh tabel. Dijalankan sekali saat server mulai."""
    pool = await get_pool()
    async with pool.acquire() as conn:
        async with conn.transaction():
            # Advisory lock agar beberapa instance yang start bersamaan tidak
            # menjalankan DDL secara paralel.
            await conn.execute("SELECT pg_advisory_xact_lock($1)", 741_852_963)
            await conn.execute(SCHEMA_SQL)
            await conn.execute(EXTRA_DDL)

    logger.info("Skema database siap.")

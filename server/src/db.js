import pg from 'pg';

const { Pool } = pg;

/**
 * Koneksi database PostgreSQL.
 *
 * DATABASE_URL diisi connection string dari penyedia cloud, misalnya:
 *   postgresql://user:password@host:5432/dbname?sslmode=require
 * Mendukung juga variabel terpisah (PGHOST, PGUSER, PGPASSWORD, ...).
 */
export const pool = new Pool({
  connectionString: process.env.DATABASE_URL || undefined,
  ssl: process.env.DATABASE_SSL === 'true' ? { rejectUnauthorized: false } : undefined,
  max: Number(process.env.PG_POOL_MAX) || 5,
  idleTimeoutMillis: 30_000,
  connectionTimeoutMillis: 10_000,
});

/** Satu query singkat. */
export async function query(text, params = []) {
  return pool.query(text, params);
}

/** Mengambil satu baris, atau null bila tidak ada. */
export async function one(text, params = []) {
  const { rows } = await pool.query(text, params);
  return rows[0] || null;
}

/** Mengambil seluruh baris. */
export async function many(text, params = []) {
  const { rows } = await pool.query(text, params);
  return rows;
}

/** Menjalankan beberapa query dalam satu transaksi. */
export async function withTransaction(fn) {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const result = await fn(client);
    await client.query('COMMIT');
    return result;
  } catch (error) {
    await client.query('ROLLBACK');
    throw error;
  } finally {
    client.release();
  }
}

/**
 * Skema database.
 *
 * Setiap "dunia" dimiliki oleh satu pasangan (`couples`). Semua data
 * (kenangan, surat, aktivitas, dsb.) menyimpan `couple_id` sehingga
 * pasangan lain tidak dapat melihat isinya.
 */
const SCHEMA = `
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
`;

/**
 * Membuat seluruh tabel bila belum ada. Dijalankan sekali saat server mulai,
 * sehingga penyedia cloud tidak perlu disiapkan manual.
 */
export async function initSchema() {
  await pool.query(SCHEMA);
}

export default pool;

/**
 * Menghapus seluruh isi aplikasi (kenangan, surat, aktivitas, lagu, dsb.)
 * tetapi tetap mempertahankan akun dan kode pasangan.
 *
 * Berguna sebelum deploy agar website yang dipasang hanya berisi data asli,
 * bukan data uji coba.
 *
 * Jalankan dari folder `server`:
 *   npm run reset -- --confirm   -> benar-benar menghapus
 *   npm run reset                -> hanya menampilkan pratinjau
 *
 * Akun yang dipertahankan bisa ditentukan lewat `.env`:
 *   KEEP_USERNAMES=bunga,kibou
 * Bila tidak diisi, seluruh anggota pasangan paling awal akan dipertahankan.
 */
import 'dotenv/config';
import { initSchema, many, one, withTransaction, pool } from '../src/db.js';

/** Tabel yang isinya dimiliki bersama oleh satu pasangan. */
const DATA_TABLES = [
  'memories',
  'letters',
  'open_when',
  'daily_answers',
  'activities',
  'important_dates',
  'surprises',
  'songs',
];

const force = process.argv.includes('--confirm');
const placeholders = (count, offset = 0) =>
  Array.from({ length: count }, (_, i) => `$${i + 1 + offset}`).join(', ');

/** Menentukan akun yang tidak boleh dihapus. */
async function pickAccountsToKeep() {
  const fromEnv = (process.env.KEEP_USERNAMES || '')
    .split(',')
    .map((name) => name.trim())
    .filter(Boolean);

  if (fromEnv.length) {
    const rows = await many(
      `SELECT id, couple_id, username FROM users WHERE username IN (${placeholders(fromEnv.length)})`,
      fromEnv
    );
    const missing = fromEnv.filter((name) => !rows.some((row) => row.username === name));
    if (missing.length) {
      throw new Error(`Akun tidak ditemukan: ${missing.join(', ')}`);
    }
    return rows;
  }

  const oldest = await one('SELECT id FROM couples ORDER BY id ASC LIMIT 1');
  if (!oldest) return [];
  return many('SELECT id, couple_id, username FROM users WHERE couple_id = $1 ORDER BY id ASC', [
    oldest.id,
  ]);
}

async function main() {
  await initSchema();

  const kept = await pickAccountsToKeep();
  if (kept.length === 0) {
    console.error('Tidak ada akun yang bisa dipertahankan. Penghapusan dibatalkan.');
    return 1;
  }

  const keptUserIds = kept.map((user) => user.id);
  const keptCoupleIds = [...new Set(kept.map((user) => user.couple_id).filter((id) => id != null))];
  const keptCodes = (await many(
    `SELECT code::text AS code FROM couples WHERE id IN (${placeholders(keptCoupleIds.length)})`,
    keptCoupleIds
  )).map((row) => row.code);

  const preview = {
    'akun dihapus': (
      await one(
        `SELECT COUNT(*)::int AS n FROM users WHERE id NOT IN (${placeholders(keptUserIds.length)})`,
        keptUserIds
      )
    ).n,
    'pasangan dihapus': (
      await one(
        `SELECT COUNT(*)::int AS n FROM couples WHERE id NOT IN (${placeholders(keptCoupleIds.length)})`,
        keptCoupleIds
      )
    ).n,
    'baris data dihapus': (
      await Promise.all(
        DATA_TABLES.map(async (table) => (await one(`SELECT COUNT(*)::int AS n FROM ${table}`)).n)
      )
    ).reduce((total, n) => total + n, 0),
    'pertanyaan harian dihapus': (
      await one('SELECT COUNT(*)::int AS n FROM daily_questions')
    ).n,
  };

  console.log('Akun yang dipertahankan:');
  for (const user of kept) {
    console.log(`  - ${user.username} (id ${user.id}, pasangan ${user.couple_id})`);
  }
  console.log('Kode pasangan tetap:', keptCodes.join(', ') || '-');
  console.log('Rencana penghapusan:', preview);

  if (!force) {
    console.log('\nIni baru pratinjau. Tambahkan --confirm untuk benar-benar menghapus.');
    return 0;
  }

  await withTransaction(async (client) => {
    // 1) Akun lain beserta seluruh datanya terhapus lewat ON DELETE CASCADE.
    await client.query(
      `DELETE FROM users WHERE id NOT IN (${placeholders(keptUserIds.length)})`,
      keptUserIds
    );

    // 2) Pasangan yang sudah tidak punya anggota.
    await client.query(
      `DELETE FROM couples WHERE id NOT IN (${placeholders(keptCoupleIds.length)})`,
      keptCoupleIds
    );

    // 3) Kosongkan seluruh data milik pasangan yang dipertahankan.
    for (const table of DATA_TABLES) {
      await client.query(`DELETE FROM ${table}`);
    }

    // 4) Pertanyaan harian bersifat global dan akan dibuat ulang otomatis.
    await client.query('DELETE FROM daily_questions');

    // 5) Kembalikan penomoran id tabel data ke awal.
    for (const table of [...DATA_TABLES, 'daily_questions']) {
      await client.query(`ALTER SEQUENCE IF EXISTS ${table}_id_seq RESTART WITH 1`);
    }
  });

  console.log('\nSelesai. Sisa isi database:');
  console.log('  users:', (await one('SELECT COUNT(*)::int AS n FROM users')).n);
  console.log('  couples:', (await one('SELECT COUNT(*)::int AS n FROM couples')).n);
  for (const table of DATA_TABLES) {
    console.log(`  ${table}:`, (await one(`SELECT COUNT(*)::int AS n FROM ${table}`)).n);
  }
  console.log('  daily_questions:', (await one('SELECT COUNT(*)::int AS n FROM daily_questions')).n);

  return 0;
}

main()
  .then(async (exitCode) => {
    await pool.end();
    process.exit(exitCode);
  })
  .catch(async (error) => {
    console.error('Reset gagal:', error.message);
    await pool.end();
    process.exit(1);
  });

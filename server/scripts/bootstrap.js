/**
 * Membuat "dunia pasangan" pertama saat database masih kosong.
 *
 * Pendaftaran hanya bisa lewat kode pasangan (LOVE-XXXXXX). Kalau database
 * benar-benar kosong (mis. setelah deploy ke server baru), belum ada satu pun
 * kode, sehingga tidak ada yang bisa mendaftar. Skrip ini menutup celah itu:
 * ia membuat satu pasangan + satu akun pertama, lalu menampilkan kode pasangan
 * yang harus dibagikan ke pasanganmu.
 *
 * Jalankan dari folder `server`:
 *   npm run bootstrap -- --username bunga --password rahasia --name "Bunga"
 *   npm run bootstrap                                   (hanya melihat status)
 *
 * Nilai juga bisa diambil dari `.env` bila argumen tidak diisi:
 *   BOOTSTRAP_USERNAME=bunga
 *   BOOTSTRAP_PASSWORD=rahasia
 *   BOOTSTRAP_NAME=Bunga
 */
import 'dotenv/config';
import bcrypt from 'bcryptjs';
import { initSchema, one, withTransaction, pool } from '../src/db.js';
import { generateCoupleCode } from '../src/utils/couple.js';

/** Mengambil nilai dari argumen CLI (`--key nilai`) atau dari `.env`. */
function readOption(key, envKey) {
  const index = process.argv.indexOf(`--${key}`);
  const fromArgs = index !== -1 ? process.argv[index + 1] : '';
  return String(fromArgs || process.env[envKey] || '').trim();
}

async function showStatus() {
  const couples = await pool.query(
    `SELECT c.id, c.code::text AS code, COUNT(u.id)::int AS members
     FROM couples c LEFT JOIN users u ON u.couple_id = c.id
     GROUP BY c.id ORDER BY c.id ASC`
  ).then((r) => r.rows);

  if (couples.length === 0) {
    console.log('Database masih kosong: belum ada pasangan maupun akun.');
    console.log('Buat yang pertama dengan:');
    console.log('  npm run bootstrap -- --username NAMA_AKUN --password PASSWORD --name "Nama Tampilan"');
    return;
  }

  console.log('Database sudah berisi:');
  for (const couple of couples) {
    const members = (
      await pool.query('SELECT username FROM users WHERE couple_id = $1 ORDER BY id ASC', [
        couple.id,
      ])
    ).rows.map((user) => user.username);
    console.log(
      `  - ${couple.code} (${couple.members}/2 anggota)${members.length ? `: ${members.join(', ')}` : ''}`
    );
  }
  console.log('\nSkrip ini tidak mengubah apa pun. Bagikan kode di atas ke pasanganmu agar ia bisa mendaftar.');
}

async function main() {
  await initSchema();

  const username = readOption('username', 'BOOTSTRAP_USERNAME').toLowerCase();
  const password = readOption('password', 'BOOTSTRAP_PASSWORD');
  const displayName = readOption('name', 'BOOTSTRAP_NAME');

  // Tanpa username/password: cukup tampilkan status, tidak mengubah data.
  if (!username || !password) {
    await showStatus();
    return 0;
  }

  const existing = await one('SELECT COUNT(*)::int AS n FROM couples');
  if (existing.n > 0) {
    console.error('Database sudah punya pasangan. Skrip bootstrap hanya untuk database kosong.');
    await showStatus();
    return 1;
  }

  if (username.length < 3) {
    console.error('Username minimal 3 karakter.');
    return 1;
  }
  if (password.length < 6) {
    console.error('Password minimal 6 karakter.');
    return 1;
  }

  // Kode dibuat acak; ulangi bila kebetulan sudah terpakai.
  let code = generateCoupleCode();
  while (await one('SELECT id FROM couples WHERE code = $1', [code])) {
    code = generateCoupleCode();
  }

  const name = displayName || username;
  const passwordHash = bcrypt.hashSync(password, 10);

  const result = await withTransaction(async (client) => {
    const couple = await client.query('INSERT INTO couples (code) VALUES ($1) RETURNING id', [code]);
    const coupleId = couple.rows[0].id;
    const user = await client.query(
      'INSERT INTO users (couple_id, username, password_hash, display_name) VALUES ($1, $2, $3, $4) RETURNING id',
      [coupleId, username, passwordHash, name]
    );
    return { coupleId, userId: user.rows[0].id };
  });

  console.log('\nSelesai. Dunia pasangan pertama sudah dibuat.');
  console.log(`  Akun     : ${username} (id ${result.userId})`);
  console.log(`  Pasangan : id ${result.coupleId}`);
  console.log(`  KODE     : ${code}`);
  console.log('\nSimpan kode ini. Pasanganmu memasukkannya di halaman daftar untuk langsung terhubung.');

  return 0;
}

main()
  .then(async (exitCode) => {
    await pool.end();
    process.exit(exitCode);
  })
  .catch(async (error) => {
    console.error('Bootstrap gagal:', error.message);
    await pool.end();
    process.exit(1);
  });

import express from 'express';
import bcrypt from 'bcryptjs';
import { one, query } from '../db.js';
import { signToken, requireAuth, PUBLIC_USER_FIELDS } from '../middleware/auth.js';
import { rateLimit } from '../middleware/rateLimit.js';
import { normalizeCoupleCode, MAX_COUPLE_MEMBERS } from '../utils/couple.js';

const router = express.Router();

// Batasi percobaan login/register untuk mencegah brute force.
const authLimiter = rateLimit({ windowMs: 15 * 60 * 1000, max: 10 });

/**
 * KF-01 Registrasi.
 *
 * Pendaftaran hanya bisa lewat KODE PASANGAN (mis. LOVE-7K2Q4M) yang
 * dibagikan dari halaman Profil. Tidak ada jalur kode master, sehingga orang
 * yang tidak menerima kode dari kalian tidak dapat membuat akun sama sekali.
 * Satu kode maksimal dipakai dua orang.
 */
router.post('/register', authLimiter, async (req, res, next) => {
  try {
    const { username, password, display_name: displayName, invite_code: inviteCode } = req.body || {};

    const rawCode = String(inviteCode || '').trim();

    if (!rawCode) {
      return res.status(400).json({ error: 'Kode pasangan wajib diisi.' });
    }
    if (!username || !password) {
      return res.status(400).json({ error: 'Username dan password wajib diisi.' });
    }
    if (String(username).trim().length < 3) {
      return res.status(400).json({ error: 'Username minimal 3 karakter.' });
    }
    if (String(password).length < 6) {
      return res.status(400).json({ error: 'Password minimal 6 karakter.' });
    }

    const cleanUsername = String(username).trim().toLowerCase();

    // Cari pasangan yang memiliki kode ini. Kode tidak dikenal = pendaftaran ditolak.
    const couple = await one('SELECT id FROM couples WHERE code = $1', [
      normalizeCoupleCode(rawCode),
    ]);

    if (!couple) {
      return res.status(403).json({ error: 'Kode pasangan salah.' });
    }

    const exists = await one('SELECT id FROM users WHERE username = $1', [cleanUsername]);
    if (exists) {
      return res.status(409).json({ error: 'Username sudah terdaftar.' });
    }

    const { rows: memberRows } = await query(
      'SELECT COUNT(*)::int AS n FROM users WHERE couple_id = $1',
      [couple.id]
    );
    if (memberRows[0].n >= MAX_COUPLE_MEMBERS) {
      return res
        .status(403)
        .json({ error: 'Kode pasangan ini sudah dipakai. Setiap pasangan hanya untuk dua orang.' });
    }

    const passwordHash = bcrypt.hashSync(String(password), 10);
    const name = (displayName && String(displayName).trim()) || cleanUsername;

    const inserted = await one(
      `INSERT INTO users (couple_id, username, password_hash, display_name)
       VALUES ($1, $2, $3, $4)
       RETURNING id`,
      [couple.id, cleanUsername, passwordHash, name]
    );

    const user = await one(`SELECT ${PUBLIC_USER_FIELDS} FROM users WHERE id = $1`, [inserted.id]);

    res.status(201).json({
      token: signToken(user),
      user,
      joined_existing: true,
    });
  } catch (error) {
    next(error);
  }
});

/** KF-01 Login: masuk ke akun yang sudah ada. */
router.post('/login', authLimiter, async (req, res, next) => {
  try {
    const { username, password } = req.body || {};

    if (!username || !password) {
      return res.status(400).json({ error: 'Username dan password wajib diisi.' });
    }

    const row = await one('SELECT * FROM users WHERE username = $1', [
      String(username).trim().toLowerCase(),
    ]);

    if (!row || !bcrypt.compareSync(String(password), row.password_hash)) {
      return res.status(401).json({ error: 'Username atau password salah.' });
    }

    const user = await one(`SELECT ${PUBLIC_USER_FIELDS} FROM users WHERE id = $1`, [row.id]);

    res.json({ token: signToken(user), user });
  } catch (error) {
    next(error);
  }
});

/** Sesi saat ini (dipakai frontend untuk restore login). */
router.get('/me', requireAuth, (req, res) => {
  res.json({ user: req.user });
});

/**
 * KF-14 Logout: token JWT bersifat stateless, sehingga pengakhiran sesi
 * dilakukan di sisi klien dengan menghapus token. Endpoint ini disediakan
 * sebagai konfirmasi bahwa server menerima permintaan logout.
 */
router.post('/logout', requireAuth, (req, res) => {
  res.json({ message: 'Sesi berhasil diakhiri.' });
});

export default router;

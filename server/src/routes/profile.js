import express from 'express';
import { many, one, query } from '../db.js';
import { requireAuth, PUBLIC_USER_FIELDS } from '../middleware/auth.js';
import { MAX_COUPLE_MEMBERS } from '../utils/couple.js';

const router = express.Router();
router.use(requireAuth);

/** Daftar anggota pasangan ini (untuk menampilkan pasangan). */
router.get('/users', async (req, res, next) => {
  try {
    const rows = await many(
      `SELECT id, username, display_name, bio, created_at,
              (avatar IS NOT NULL AND avatar <> '') AS has_avatar
       FROM users WHERE couple_id = $1 ORDER BY created_at ASC`,
      [req.user.couple_id]
    );
    res.json(rows);
  } catch (error) {
    next(error);
  }
});

/**
 * Kode pasangan milik akun ini.
 * Kode ini dibagikan ke pasangan agar ia bisa mendaftar dan langsung terhubung.
 */
router.get('/couple', async (req, res, next) => {
  try {
    const couple = await one('SELECT id, code, created_at FROM couples WHERE id = $1', [
      req.user.couple_id,
    ]);
    if (!couple) return res.status(404).json({ error: 'Data pasangan tidak ditemukan.' });

    const { rows } = await query(
      'SELECT COUNT(*)::int AS n FROM users WHERE couple_id = $1',
      [couple.id]
    );
    const members = rows[0].n;

    res.json({
      code: couple.code,
      member_count: members,
      max_members: MAX_COUPLE_MEMBERS,
      connected: members >= MAX_COUPLE_MEMBERS,
    });
  } catch (error) {
    next(error);
  }
});

/**
 * Mengirim foto profil sebagai berkas gambar biner.
 * Dipisah dari data profil agar browser bisa meng-cache-nya.
 */
router.get('/users/:id/avatar', async (req, res, next) => {
  try {
    const row = await one('SELECT avatar FROM users WHERE id = $1 AND couple_id = $2', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!row || !row.avatar) {
      return res.status(404).json({ error: 'Foto profil tidak ditemukan.' });
    }

    const match = /^data:(image\/[a-zA-Z0-9.+-]+);base64,(.+)$/s.exec(row.avatar);
    if (!match) return res.status(404).json({ error: 'Format foto profil tidak dikenali.' });

    const [, mime, base64] = match;
    const buffer = Buffer.from(base64, 'base64');

    res.set('Content-Type', mime);
    res.set('Cache-Control', 'private, max-age=31536000, immutable');
    res.set('Content-Length', String(buffer.length));
    res.end(buffer);
  } catch (error) {
    next(error);
  }
});

/** KF-12 Profile Settings: ambil profil sendiri. */
router.get('/', async (req, res, next) => {
  try {
    const user = await one(`SELECT ${PUBLIC_USER_FIELDS} FROM users WHERE id = $1`, [req.user.id]);
    res.json(user);
  } catch (error) {
    next(error);
  }
});

/** KF-12: ubah nama tampilan, foto profil (avatar), dan info personal. */
router.put('/', async (req, res, next) => {
  try {
    const { display_name: displayName, avatar, bio } = req.body || {};

    if (displayName !== undefined && !String(displayName).trim()) {
      return res.status(400).json({ error: 'Nama tampilan tidak boleh kosong.' });
    }

    const current = await one('SELECT display_name, avatar, bio FROM users WHERE id = $1', [
      req.user.id,
    ]);

    await one(
      `UPDATE users SET display_name = $1, avatar = $2, bio = $3 WHERE id = $4 RETURNING id`,
      [
        displayName !== undefined ? String(displayName).trim() : current.display_name,
        avatar !== undefined ? avatar || null : current.avatar,
        bio !== undefined ? bio || null : current.bio,
        req.user.id,
      ]
    );

    const user = await one(`SELECT ${PUBLIC_USER_FIELDS} FROM users WHERE id = $1`, [req.user.id]);
    res.json(user);
  } catch (error) {
    next(error);
  }
});

export default router;

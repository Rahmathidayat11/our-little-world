import express from 'express';
import { many, one } from '../db.js';
import { requireAuth } from '../middleware/auth.js';

const router = express.Router();
router.use(requireAuth);

/** KF-11 Music Player: daftar lagu latar (shared dalam satu pasangan). */
router.get('/', async (req, res, next) => {
  try {
    const rows = await many(
      `SELECT s.*, u.display_name AS added_by
       FROM songs s JOIN users u ON u.id = s.user_id
       WHERE s.couple_id = $1
       ORDER BY s.id DESC`,
      [req.user.couple_id]
    );
    res.json(rows);
  } catch (error) {
    next(error);
  }
});

/** KF-11: tambah lagu (cukup tautan Spotify; judul & artis diisi otomatis). */
router.post('/', async (req, res, next) => {
  try {
    const { title, artist, url } = req.body || {};
    if (!url || !String(url).trim()) {
      return res.status(400).json({ error: 'Tautan Spotify wajib diisi.' });
    }

    const row = await one(
      `INSERT INTO songs (couple_id, user_id, title, artist, url)
       VALUES ($1, $2, $3, $4, $5)
       RETURNING *`,
      [
        req.user.couple_id,
        req.user.id,
        String(title || '').trim() || 'Lagu Spotify',
        String(artist || '').trim() || null,
        String(url).trim(),
      ]
    );

    res.status(201).json(row);
  } catch (error) {
    next(error);
  }
});

/** KF-11: hapus lagu. */
router.delete('/:id', async (req, res, next) => {
  try {
    const row = await one('DELETE FROM songs WHERE id = $1 AND couple_id = $2 RETURNING id', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!row) return res.status(404).json({ error: 'Lagu tidak ditemukan.' });
    res.json({ message: 'Lagu dihapus.' });
  } catch (error) {
    next(error);
  }
});

export default router;

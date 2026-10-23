import express from 'express';
import { many, one } from '../db.js';
import { requireAuth } from '../middleware/auth.js';
import { todayISO } from '../utils/date.js';

const router = express.Router();
router.use(requireAuth);

/**
 * KF-10 Special Surprise: daftar kejutan.
 * Konten hanya dikirim jika tanggal reveal sudah tiba atau lewat.
 */
router.get('/', async (req, res, next) => {
  try {
    const rows = await many(
      `SELECT s.*, u.display_name AS author_name
       FROM surprises s JOIN users u ON u.id = s.user_id
       WHERE s.couple_id = $1
       ORDER BY s.reveal_date ASC`,
      [req.user.couple_id]
    );

    const today = todayISO();

    res.json(
      rows.map((s) => {
        const revealed = s.reveal_date <= today;
        return {
          ...s,
          revealed,
          content: revealed ? s.content : null,
        };
      })
    );
  } catch (error) {
    next(error);
  }
});

/** KF-10: buat kejutan. */
router.post('/', async (req, res, next) => {
  try {
    const { title, content, reveal_date: revealDate } = req.body || {};
    if (!title || !String(title).trim()) {
      return res.status(400).json({ error: 'Judul kejutan wajib diisi.' });
    }
    if (!content || !String(content).trim()) {
      return res.status(400).json({ error: 'Isi kejutan wajib diisi.' });
    }
    if (!revealDate) {
      return res.status(400).json({ error: 'Tanggal muncul wajib diisi.' });
    }

    const row = await one(
      `INSERT INTO surprises (couple_id, user_id, title, content, reveal_date)
       VALUES ($1, $2, $3, $4, $5)
       RETURNING *`,
      [
        req.user.couple_id,
        req.user.id,
        String(title).trim(),
        String(content).trim(),
        revealDate,
      ]
    );

    res.status(201).json(row);
  } catch (error) {
    next(error);
  }
});

/** KF-10: ubah kejutan. */
router.put('/:id', async (req, res, next) => {
  try {
    const existing = await one('SELECT * FROM surprises WHERE id = $1 AND couple_id = $2', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!existing) return res.status(404).json({ error: 'Kejutan tidak ditemukan.' });

    const { title, content, reveal_date: revealDate } = req.body || {};

    const row = await one(
      `UPDATE surprises SET title = $1, content = $2, reveal_date = $3
       WHERE id = $4 AND couple_id = $5
       RETURNING *`,
      [
        title !== undefined ? String(title).trim() : existing.title,
        content !== undefined ? String(content).trim() : existing.content,
        revealDate !== undefined ? revealDate : existing.reveal_date,
        existing.id,
        req.user.couple_id,
      ]
    );

    res.json(row);
  } catch (error) {
    next(error);
  }
});

/** KF-10: hapus kejutan. */
router.delete('/:id', async (req, res, next) => {
  try {
    const row = await one('DELETE FROM surprises WHERE id = $1 AND couple_id = $2 RETURNING id', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!row) return res.status(404).json({ error: 'Kejutan tidak ditemukan.' });
    res.json({ message: 'Kejutan dihapus.' });
  } catch (error) {
    next(error);
  }
});

export default router;

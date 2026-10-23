import express from 'express';
import { many, one } from '../db.js';
import { requireAuth } from '../middleware/auth.js';

const router = express.Router();
router.use(requireAuth);

/** KF-09 Important Dates: daftar tanggal penting milik pasangan ini. */
router.get('/', async (req, res, next) => {
  try {
    const rows = await many(
      `SELECT d.*, u.display_name AS author_name
       FROM important_dates d JOIN users u ON u.id = d.user_id
       WHERE d.couple_id = $1
       ORDER BY d."date" ASC`,
      [req.user.couple_id]
    );
    res.json(rows);
  } catch (error) {
    next(error);
  }
});

/** KF-09: tambah tanggal penting. */
router.post('/', async (req, res, next) => {
  try {
    const { title, date, type, recurring, note } = req.body || {};
    if (!title || !String(title).trim()) {
      return res.status(400).json({ error: 'Nama tanggal wajib diisi.' });
    }
    if (!date) {
      return res.status(400).json({ error: 'Tanggal wajib diisi.' });
    }

    const row = await one(
      `INSERT INTO important_dates (couple_id, user_id, title, "date", type, recurring, note)
       VALUES ($1, $2, $3, $4, $5, $6, $7)
       RETURNING *`,
      [
        req.user.couple_id,
        req.user.id,
        String(title).trim(),
        date,
        type || 'lainnya',
        recurring === undefined ? 1 : recurring ? 1 : 0,
        note || null,
      ]
    );

    res.status(201).json(row);
  } catch (error) {
    next(error);
  }
});

/** KF-09: ubah tanggal penting. */
router.put('/:id', async (req, res, next) => {
  try {
    const existing = await one('SELECT * FROM important_dates WHERE id = $1 AND couple_id = $2', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!existing) return res.status(404).json({ error: 'Tanggal tidak ditemukan.' });

    const { title, date, type, recurring, note } = req.body || {};

    const row = await one(
      `UPDATE important_dates SET title = $1, "date" = $2, type = $3, recurring = $4, note = $5
       WHERE id = $6
       RETURNING *`,
      [
        title !== undefined ? String(title).trim() : existing.title,
        date !== undefined ? date : existing.date,
        type !== undefined ? type : existing.type,
        recurring !== undefined ? (recurring ? 1 : 0) : existing.recurring,
        note !== undefined ? note || null : existing.note,
        existing.id,
      ]
    );

    res.json(row);
  } catch (error) {
    next(error);
  }
});

/** KF-09: hapus tanggal penting. */
router.delete('/:id', async (req, res, next) => {
  try {
    const row = await one(
      'DELETE FROM important_dates WHERE id = $1 AND couple_id = $2 RETURNING id',
      [req.params.id, req.user.couple_id]
    );
    if (!row) return res.status(404).json({ error: 'Tanggal tidak ditemukan.' });
    res.json({ message: 'Tanggal dihapus.' });
  } catch (error) {
    next(error);
  }
});

export default router;

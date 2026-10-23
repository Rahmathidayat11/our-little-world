import express from 'express';
import { many, one } from '../db.js';
import { requireAuth } from '../middleware/auth.js';

const router = express.Router();
router.use(requireAuth);

/** KF-08 Shared Activities: daftar aktivitas bersama pasangan ini. */
router.get('/', async (req, res, next) => {
  try {
    const rows = await many(
      `SELECT a.*, u.display_name AS author_name, d.display_name AS done_by_name
       FROM activities a
       JOIN users u ON u.id = a.user_id
       LEFT JOIN users d ON d.id = a.done_by
       WHERE a.couple_id = $1
       ORDER BY a.done ASC, a.id DESC`,
      [req.user.couple_id]
    );
    res.json(rows);
  } catch (error) {
    next(error);
  }
});

/** KF-08: tambah aktivitas. */
router.post('/', async (req, res, next) => {
  try {
    const { title, description } = req.body || {};
    if (!title || !String(title).trim()) {
      return res.status(400).json({ error: 'Nama aktivitas wajib diisi.' });
    }

    const row = await one(
      `INSERT INTO activities (couple_id, user_id, title, description)
       VALUES ($1, $2, $3, $4)
       RETURNING *`,
      [req.user.couple_id, req.user.id, String(title).trim(), description || null]
    );

    res.status(201).json(row);
  } catch (error) {
    next(error);
  }
});

/** KF-08: ubah aktivitas. */
router.put('/:id', async (req, res, next) => {
  try {
    const existing = await one('SELECT * FROM activities WHERE id = $1 AND couple_id = $2', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!existing) return res.status(404).json({ error: 'Aktivitas tidak ditemukan.' });

    const { title, description } = req.body || {};

    const row = await one(
      `UPDATE activities SET title = $1, description = $2 WHERE id = $3
       RETURNING *`,
      [
        title !== undefined ? String(title).trim() : existing.title,
        description !== undefined ? description || null : existing.description,
        existing.id,
      ]
    );

    res.json(row);
  } catch (error) {
    next(error);
  }
});

/** KF-08: tandai selesai / belum selesai. */
router.patch('/:id/toggle', async (req, res, next) => {
  try {
    const existing = await one('SELECT * FROM activities WHERE id = $1 AND couple_id = $2', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!existing) return res.status(404).json({ error: 'Aktivitas tidak ditemukan.' });

    const nextDone = existing.done ? 0 : 1;

    const row = await one(
      `UPDATE activities SET done = $1, done_by = $2, done_at = $3 WHERE id = $4
       RETURNING *`,
      [
        nextDone,
        nextDone ? req.user.id : null,
        nextDone ? new Date().toISOString() : null,
        existing.id,
      ]
    );

    res.json(row);
  } catch (error) {
    next(error);
  }
});

/** KF-08: hapus aktivitas. */
router.delete('/:id', async (req, res, next) => {
  try {
    const row = await one('DELETE FROM activities WHERE id = $1 AND couple_id = $2 RETURNING id', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!row) return res.status(404).json({ error: 'Aktivitas tidak ditemukan.' });
    res.json({ message: 'Aktivitas dihapus.' });
  } catch (error) {
    next(error);
  }
});

export default router;

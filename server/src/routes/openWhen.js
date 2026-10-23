import express from 'express';
import { many, one } from '../db.js';
import { requireAuth } from '../middleware/auth.js';

const router = express.Router();
router.use(requireAuth);

/** KF-06 Open When: daftar pesan bersyarat milik pasangan ini. */
router.get('/', async (req, res, next) => {
  try {
    const rows = await many(
      `SELECT o.*, u.display_name AS author_name
       FROM open_when o JOIN users u ON u.id = o.user_id
       WHERE o.couple_id = $1
       ORDER BY o.category ASC, o.id DESC`,
      [req.user.couple_id]
    );
    res.json(rows);
  } catch (error) {
    next(error);
  }
});

router.get('/:id', async (req, res, next) => {
  try {
    const row = await one('SELECT * FROM open_when WHERE id = $1 AND couple_id = $2', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!row) return res.status(404).json({ error: 'Pesan tidak ditemukan.' });
    res.json(row);
  } catch (error) {
    next(error);
  }
});

/** KF-06: buat pesan "open when". */
router.post('/', async (req, res, next) => {
  try {
    const { category, title, content } = req.body || {};
    if (!category || !String(category).trim()) {
      return res.status(400).json({ error: 'Kategori wajib dipilih.' });
    }
    if (!title || !String(title).trim()) {
      return res.status(400).json({ error: 'Judul pesan wajib diisi.' });
    }
    if (!content || !String(content).trim()) {
      return res.status(400).json({ error: 'Isi pesan wajib diisi.' });
    }

    const row = await one(
      `INSERT INTO open_when (couple_id, user_id, category, title, content)
       VALUES ($1, $2, $3, $4, $5)
       RETURNING *`,
      [
        req.user.couple_id,
        req.user.id,
        String(category).trim(),
        String(title).trim(),
        String(content).trim(),
      ]
    );

    res.status(201).json(row);
  } catch (error) {
    next(error);
  }
});

/** KF-06: ubah pesan. */
router.put('/:id', async (req, res, next) => {
  try {
    const existing = await one('SELECT * FROM open_when WHERE id = $1 AND couple_id = $2', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!existing) return res.status(404).json({ error: 'Pesan tidak ditemukan.' });

    const { category, title, content } = req.body || {};

    const row = await one(
      `UPDATE open_when SET category = $1, title = $2, content = $3 WHERE id = $4
       RETURNING *`,
      [
        category !== undefined ? String(category).trim() : existing.category,
        title !== undefined ? String(title).trim() : existing.title,
        content !== undefined ? String(content).trim() : existing.content,
        existing.id,
      ]
    );

    res.json(row);
  } catch (error) {
    next(error);
  }
});

/** KF-06: hapus pesan. */
router.delete('/:id', async (req, res, next) => {
  try {
    const row = await one('DELETE FROM open_when WHERE id = $1 AND couple_id = $2 RETURNING id', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!row) return res.status(404).json({ error: 'Pesan tidak ditemukan.' });
    res.json({ message: 'Pesan dihapus.' });
  } catch (error) {
    next(error);
  }
});

export default router;

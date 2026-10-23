import express from 'express';
import { many, one } from '../db.js';
import { requireAuth } from '../middleware/auth.js';

const router = express.Router();
router.use(requireAuth);

/** KF-05 Love Letters: daftar surat milik pasangan ini. */
router.get('/', async (req, res, next) => {
  try {
    const rows = await many(
      `SELECT l.*, u.display_name AS author_name,
              (u.avatar IS NOT NULL AND u.avatar <> '') AS author_has_avatar
       FROM letters l JOIN users u ON u.id = l.user_id
       WHERE l.couple_id = $1
       ORDER BY l.updated_at DESC, l.id DESC`,
      [req.user.couple_id]
    );
    res.json(rows);
  } catch (error) {
    next(error);
  }
});

router.get('/:id', async (req, res, next) => {
  try {
    const row = await one('SELECT * FROM letters WHERE id = $1 AND couple_id = $2', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!row) return res.status(404).json({ error: 'Surat tidak ditemukan.' });
    res.json(row);
  } catch (error) {
    next(error);
  }
});

/** KF-05: buat surat. */
router.post('/', async (req, res, next) => {
  try {
    const { title, recipient, content } = req.body || {};
    if (!title || !String(title).trim()) {
      return res.status(400).json({ error: 'Judul surat wajib diisi.' });
    }
    if (!content || !String(content).trim()) {
      return res.status(400).json({ error: 'Isi surat wajib diisi.' });
    }

    const row = await one(
      `INSERT INTO letters (couple_id, user_id, title, recipient, content)
       VALUES ($1, $2, $3, $4, $5)
       RETURNING *`,
      [
        req.user.couple_id,
        req.user.id,
        String(title).trim(),
        recipient || null,
        String(content).trim(),
      ]
    );

    res.status(201).json(row);
  } catch (error) {
    next(error);
  }
});

/** KF-05: ubah surat. */
router.put('/:id', async (req, res, next) => {
  try {
    const existing = await one('SELECT * FROM letters WHERE id = $1 AND couple_id = $2', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!existing) return res.status(404).json({ error: 'Surat tidak ditemukan.' });

    const { title, recipient, content, favorite } = req.body || {};

    const row = await one(
      `UPDATE letters SET title = $1, recipient = $2, content = $3, favorite = $4,
       updated_at = now() WHERE id = $5
       RETURNING *`,
      [
        title !== undefined ? String(title).trim() : existing.title,
        recipient !== undefined ? recipient || null : existing.recipient,
        content !== undefined ? String(content).trim() : existing.content,
        favorite !== undefined ? (favorite ? 1 : 0) : existing.favorite,
        existing.id,
      ]
    );

    res.json(row);
  } catch (error) {
    next(error);
  }
});

/** KF-05: hapus surat. */
router.delete('/:id', async (req, res, next) => {
  try {
    const row = await one('DELETE FROM letters WHERE id = $1 AND couple_id = $2 RETURNING id', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!row) return res.status(404).json({ error: 'Surat tidak ditemukan.' });
    res.json({ message: 'Surat dihapus.' });
  } catch (error) {
    next(error);
  }
});

export default router;

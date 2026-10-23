import express from 'express';
import { many, one } from '../db.js';
import { requireAuth } from '../middleware/auth.js';

const router = express.Router();
router.use(requireAuth);

/**
 * KF-04 Our Memories: daftar semua kenangan milik pasangan ini.
 *
 * Foto TIDAK ikut dikirim dalam bentuk base64 di sini karena ukurannya besar
 * dan membuat respons lambat. Yang dikirim hanya penanda `has_photo`;
 * gambarnya diambil terpisah lewat endpoint `/:id/photo` dan di-cache browser.
 */
router.get('/', async (req, res, next) => {
  try {
    const rows = await many(
      `SELECT m.id, m.user_id, m.title, m.memory_date, m.description, m.created_at,
              (m.photo IS NOT NULL AND m.photo <> '') AS has_photo,
              u.display_name AS author_name,
              (u.avatar IS NOT NULL AND u.avatar <> '') AS author_has_avatar
       FROM memories m JOIN users u ON u.id = m.user_id
       WHERE m.couple_id = $1
       ORDER BY COALESCE(NULLIF(m.memory_date, '')::date, m.created_at::date) DESC, m.id DESC`,
      [req.user.couple_id]
    );
    res.json(rows);
  } catch (error) {
    next(error);
  }
});

/**
 * Mengirim satu foto kenangan sebagai berkas gambar biner.
 * Dipisah dari endpoint daftar agar browser dapat meng-cache dan
 * memuatnya secara bertahap (lazy loading).
 */
router.get('/:id/photo', async (req, res, next) => {
  try {
    const row = await one('SELECT photo FROM memories WHERE id = $1 AND couple_id = $2', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!row || !row.photo) return res.status(404).json({ error: 'Foto tidak ditemukan.' });

    // Foto disimpan sebagai data URL: "data:image/jpeg;base64,xxxx".
    const match = /^data:(image\/[a-zA-Z0-9.+-]+);base64,(.+)$/s.exec(row.photo);
    if (!match) return res.status(404).json({ error: 'Format foto tidak dikenali.' });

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

router.get('/:id', async (req, res, next) => {
  try {
    const row = await one('SELECT * FROM memories WHERE id = $1 AND couple_id = $2', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!row) return res.status(404).json({ error: 'Kenangan tidak ditemukan.' });
    res.json(row);
  } catch (error) {
    next(error);
  }
});

/** KF-04: tambah kenangan (foto, judul, tanggal, deskripsi). */
router.post('/', async (req, res, next) => {
  try {
    const { title, memory_date: memoryDate, description, photo } = req.body || {};
    if (!title || !String(title).trim()) {
      return res.status(400).json({ error: 'Judul kenangan wajib diisi.' });
    }

    const row = await one(
      `INSERT INTO memories (couple_id, user_id, title, memory_date, description, photo)
       VALUES ($1, $2, $3, $4, $5, $6)
       RETURNING *`,
      [
        req.user.couple_id,
        req.user.id,
        String(title).trim(),
        memoryDate || null,
        description || null,
        photo || null,
      ]
    );

    res.status(201).json(row);
  } catch (error) {
    next(error);
  }
});

/** KF-04: ubah kenangan. */
router.put('/:id', async (req, res, next) => {
  try {
    const existing = await one('SELECT * FROM memories WHERE id = $1 AND couple_id = $2', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!existing) return res.status(404).json({ error: 'Kenangan tidak ditemukan.' });

    const { title, memory_date: memoryDate, description, photo } = req.body || {};

    const row = await one(
      `UPDATE memories SET title = $1, memory_date = $2, description = $3, photo = $4
       WHERE id = $5
       RETURNING *`,
      [
        title !== undefined ? String(title).trim() : existing.title,
        memoryDate !== undefined ? memoryDate || null : existing.memory_date,
        description !== undefined ? description || null : existing.description,
        photo !== undefined ? photo || null : existing.photo,
        existing.id,
      ]
    );

    res.json(row);
  } catch (error) {
    next(error);
  }
});

/** KF-04: hapus kenangan. */
router.delete('/:id', async (req, res, next) => {
  try {
    const row = await one('DELETE FROM memories WHERE id = $1 AND couple_id = $2 RETURNING id', [
      req.params.id,
      req.user.couple_id,
    ]);
    if (!row) return res.status(404).json({ error: 'Kenangan tidak ditemukan.' });
    res.json({ message: 'Kenangan dihapus.' });
  } catch (error) {
    next(error);
  }
});

export default router;

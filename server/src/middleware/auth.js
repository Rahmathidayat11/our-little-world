import jwt from 'jsonwebtoken';
import { one } from '../db.js';

const JWT_SECRET = process.env.JWT_SECRET || 'our-little-world-dev-secret';
const JWT_EXPIRES_IN = process.env.JWT_EXPIRES_IN || '7d';

export function signToken(user) {
  return jwt.sign({ id: user.id, username: user.username }, JWT_SECRET, {
    expiresIn: JWT_EXPIRES_IN,
  });
}

/**
 * Middleware: memastikan request memiliki token JWT yang valid.
 *
 * Token dibaca dari header `Authorization: Bearer ...`. Untuk permintaan
 * gambar (<img src>) yang tidak bisa menyertakan header, token boleh
 * dikirim lewat query `?token=...`.
 */
export async function requireAuth(req, res, next) {
  const header = req.headers.authorization || '';
  const token = header.startsWith('Bearer ') ? header.slice(7) : req.query?.token || null;

  if (!token) {
    return res.status(401).json({ error: 'Token tidak ditemukan. Silakan login kembali.' });
  }

  try {
    const payload = jwt.verify(token, JWT_SECRET);
    // Hanya ambil penanda ada/tidaknya avatar; isi base64-nya terlalu besar
    // untuk dibawa di setiap permintaan dan diambil terpisah lewat endpoint gambar.
    const user = await one(
      `SELECT id, couple_id, username, display_name, bio,
              (avatar IS NOT NULL AND avatar <> '') AS has_avatar
       FROM users WHERE id = $1`,
      [payload.id]
    );

    if (!user) {
      return res.status(401).json({ error: 'Akun tidak ditemukan.' });
    }

    req.user = user;
    next();
  } catch {
    return res.status(401).json({ error: 'Sesi tidak valid atau telah berakhir.' });
  }
}

/** Kolom pengguna yang aman dikirim ke klien (tanpa base64 avatar). */
export const PUBLIC_USER_FIELDS =
  "id, username, display_name, bio, created_at, (avatar IS NOT NULL AND avatar <> '') AS has_avatar";

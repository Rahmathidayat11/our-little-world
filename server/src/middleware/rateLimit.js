/**
 * Rate limiter sederhana berbasis memori.
 *
 * Dipakai untuk membatasi percobaan login/register agar tidak bisa
 * di-brute force. Cukup untuk aplikasi dua pengguna; hitungan disimpan
 * per alamat IP dan direset otomatis setelah jendela waktu berakhir.
 */
export function rateLimit({ windowMs = 15 * 60 * 1000, max = 10, message } = {}) {
  const hits = new Map();

  // Bersihkan entri kedaluwarsa secara berkala agar memori tidak menumpuk.
  const cleanup = setInterval(() => {
    const now = Date.now();
    for (const [key, entry] of hits) {
      if (entry.resetAt <= now) hits.delete(key);
    }
  }, windowMs);
  cleanup.unref?.();

  return (req, res, next) => {
    const key = req.ip || 'unknown';
    const now = Date.now();
    const entry = hits.get(key);

    if (!entry || entry.resetAt <= now) {
      hits.set(key, { count: 1, resetAt: now + windowMs });
      return next();
    }

    entry.count += 1;
    if (entry.count > max) {
      const retryAfter = Math.ceil((entry.resetAt - now) / 1000);
      res.set('Retry-After', String(retryAfter));
      return res.status(429).json({
        error: message || 'Terlalu banyak percobaan. Coba lagi beberapa saat lagi.',
      });
    }

    return next();
  };
}

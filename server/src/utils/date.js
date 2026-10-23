/**
 * Utilitas tanggal untuk server.
 *
 * Selalu memakai waktu lokal mesin, bukan UTC. `toISOString()` mengembalikan
 * tanggal UTC sehingga untuk zona waktu seperti Asia/Jakarta (UTC+7) akan
 * menghasilkan tanggal kemarin antara pukul 00:00 - 06:59.
 */

/** Ubah objek Date menjadi YYYY-MM-DD memakai waktu lokal. */
export function toISODate(date = new Date()) {
  const d = date instanceof Date ? date : new Date(date);
  const month = String(d.getMonth() + 1).padStart(2, '0');
  const day = String(d.getDate()).padStart(2, '0');
  return `${d.getFullYear()}-${month}-${day}`;
}

/** Tanggal hari ini dalam format YYYY-MM-DD. */
export function todayISO() {
  return toISODate(new Date());
}

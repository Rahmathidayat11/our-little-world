/** Tanggal tujuan hitung mundur. */
export const TARGET_DATE = new Date('2027-01-09T00:00:00');

/** Format tanggal Indonesia. */
export function formatDate(value) {
  if (!value) return '-';
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return '-';
  return date.toLocaleDateString('id-ID', {
    day: 'numeric',
    month: 'long',
    year: 'numeric',
  });
}

/** Format tanggal + jam. */
export function formatDateTime(value) {
  if (!value) return '-';
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return '-';
  return date.toLocaleString('id-ID', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

/** Selisih hari dari hari ini ke tanggal tertentu (bisa negatif). */
export function daysUntil(value) {
  const target = new Date(value);
  if (Number.isNaN(target.getTime())) return 0;
  const today = new Date();
  today.setHours(0, 0, 0, 0);
  target.setHours(0, 0, 0, 0);
  return Math.round((target - today) / 86400000);
}

/** Label relatif untuk tanggal penting, contoh: "dalam 12 hari". */
export function relativeLabel(value) {
  const diff = daysUntil(value);
  if (diff === 0) return 'Hari ini!';
  if (diff === 1) return 'Besok';
  if (diff > 1) return `${diff} hari lagi`;
  if (diff === -1) return 'Kemarin';
  return `${Math.abs(diff)} hari lalu`;
}

/** Sapaan berdasarkan jam saat ini. */
export function greeting() {
  const hour = new Date().getHours();
  if (hour < 11) return 'Selamat pagi';
  if (hour < 15) return 'Selamat siang';
  if (hour < 19) return 'Selamat sore';
  return 'Selamat malam';
}

/** Ubah objek Date menjadi YYYY-MM-DD memakai waktu lokal (bukan UTC). */
export function toISODate(date) {
  const d = date instanceof Date ? date : new Date(date);
  const month = String(d.getMonth() + 1).padStart(2, '0');
  const day = String(d.getDate()).padStart(2, '0');
  return `${d.getFullYear()}-${month}-${day}`;
}

/** Tanggal hari ini dalam format YYYY-MM-DD. */
export function todayISO() {
  return toISODate(new Date());
}

/**
 * Penentu musim otomatis berdasarkan tanggal (4 musim, belahan utara).
 *
 * Pembagian musim mengikuti konvensi meteorologi:
 *   Semi  : 1 Maret  – 31 Mei
 *   Panas : 1 Juni   – 31 Agustus
 *   Gugur : 1 September – 30 November
 *   Dingin: 1 Desember  – akhir Februari
 */

export const SEASONS = [
  { value: 'spring', label: 'Semi', months: 'Maret - Mei', icon: 'sparkle' },
  { value: 'summer', label: 'Panas', months: 'Juni - Agustus', icon: 'star' },
  { value: 'autumn', label: 'Gugur', months: 'September - November', icon: 'leaf' },
  { value: 'winter', label: 'Dingin', months: 'Desember - Februari', icon: 'snowflake' },
];

const BY_MONTH = ['winter', 'winter', 'spring', 'spring', 'spring', 'summer', 'summer', 'summer', 'autumn', 'autumn', 'autumn', 'winter'];

/**
 * Menentukan musim dari sebuah tanggal.
 * @param {Date} [date] tanggal acuan, default hari ini
 * @returns {'spring'|'summer'|'autumn'|'winter'}
 */
export function seasonFromDate(date = new Date()) {
  return BY_MONTH[date.getMonth()];
}

/** Mengambil detail musim (label, rentang bulan, ikon) dari nilai musim. */
export function seasonMeta(value) {
  return SEASONS.find((s) => s.value === value) || SEASONS[0];
}

/** Memvalidasi nilai musim yang tersimpan agar tidak merusak tema. */
export function isValidSeason(value) {
  return SEASONS.some((s) => s.value === value);
}

import { reactive, watchEffect } from 'vue';
import { isValidSeason, seasonFromDate, seasonMeta } from '@/utils/season';

const STORAGE_KEY = 'olw-season';

/**
 * Tema musiman aplikasi.
 * - mode 'auto'   : musim mengikuti tanggal hari ini
 * - mode 'manual' : musim dipilih sendiri oleh pengguna
 * Pilihan disimpan di localStorage supaya tetap sama saat dibuka lagi.
 *
 * State dan aksi digabung dalam satu objek reaktif agar template cukup
 * memakai `season.setMode(...)` / `season.setSeason(...)`.
 */
const season = reactive({
  mode: 'auto',
  manualSeason: seasonFromDate(),
  activeSeason: seasonFromDate(),
  meta: seasonMeta(seasonFromDate()),

  /** Mengganti cara penentuan musim: 'auto' atau 'manual'. */
  setMode(next) {
    season.mode = next === 'manual' ? 'manual' : 'auto';
    persist();
  },

  /** Memilih musim tertentu; otomatis berpindah ke mode manual. */
  setSeason(value) {
    if (!isValidSeason(value)) return;
    season.manualSeason = value;
    season.mode = 'manual';
    persist();
  },
});

/** Menuliskan musim ke atribut <html data-season> agar seluruh CSS mengikuti. */
function apply() {
  if (typeof document === 'undefined') return;
  document.documentElement.setAttribute('data-season', season.activeSeason);
}

// Hitung ulang musim aktif setiap kali mode atau pilihan manual berubah.
watchEffect(() => {
  season.activeSeason = season.mode === 'manual' ? season.manualSeason : seasonFromDate();
  season.meta = seasonMeta(season.activeSeason);
  apply();
});

function persist() {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify({ mode: season.mode, manualSeason: season.manualSeason }));
  } catch {
    // Abaikan bila localStorage tidak tersedia.
  }
}

/** Memulihkan pengaturan tersimpan dan menerapkan temanya. */
function init() {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw) {
      const saved = JSON.parse(raw);
      if (saved.mode === 'manual' || saved.mode === 'auto') season.mode = saved.mode;
      if (isValidSeason(saved.manualSeason)) season.manualSeason = saved.manualSeason;
    }
  } catch {
    // Abaikan data rusak dan pakai nilai bawaan.
  }
  season.activeSeason = season.mode === 'manual' ? season.manualSeason : seasonFromDate();
  season.meta = seasonMeta(season.activeSeason);
  apply();
  return season.activeSeason;
}

export function useSeasonStore() {
  return { season, init };
}

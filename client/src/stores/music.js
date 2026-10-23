import { defineStore } from 'pinia';
import { ref, computed } from 'vue';
import { toSpotifyEmbed, spotifyEmbedHeight } from '@/utils/spotify';

/**
 * Store Music Player (KF-11) berbasis Spotify. Karena pemutaran dilakukan oleh
 * Spotify Embed (iframe), store hanya mengelola daftar lagu dan lagu terpilih,
 * sehingga pilihan tetap tersimpan saat pengguna berpindah halaman.
 */
export const useMusicStore = defineStore('music', () => {
  const playlist = ref([]);
  const currentIndex = ref(-1);

  const currentSong = computed(() =>
    currentIndex.value >= 0 ? playlist.value[currentIndex.value] || null : null
  );

  const embedUrl = computed(() =>
    currentSong.value ? toSpotifyEmbed(currentSong.value.url) : ''
  );

  const embedHeight = computed(() =>
    currentSong.value ? spotifyEmbedHeight(currentSong.value.url) : 152
  );

  /** True bila ada lagu yang sudah terpilih (sedang/akan diputar). */
  const hasActivePlayback = computed(() => currentIndex.value >= 0 && Boolean(currentSong.value));

  /**
   * Menyusun ulang daftar putar.
   * @param {Array} songs daftar lagu dari API (urut terbaru lebih dulu)
   * @param {{ keepCurrent?: boolean }} opts keepCurrent=false memilih lagu terbaru
   *   (dipakai saat pertama kali memuat / setelah menambah lagu), true untuk
   *   mempertahankan lagu yang sedang diputar (dipakai saat menyegarkan daftar).
   */
  function setPlaylist(songs, { keepCurrent = true } = {}) {
    const previousId = currentSong.value ? currentSong.value.id : null;
    const list = songs || [];
    const previousIndex = list.findIndex((s) => s.id === previousId);

    playlist.value = list;

    if (!list.length) {
      currentIndex.value = -1;
      return;
    }
    // Saat daftar diurutkan terbaru lebih dulu, index 0 adalah lagu terbaru.
    currentIndex.value = keepCurrent && previousIndex >= 0 ? previousIndex : 0;
  }

  function next() {
    if (!playlist.value.length) return;
    currentIndex.value = (currentIndex.value + 1) % playlist.value.length;
  }

  function prev() {
    if (!playlist.value.length) return;
    currentIndex.value =
      (currentIndex.value - 1 + playlist.value.length) % playlist.value.length;
  }

  function selectSong(index) {
    currentIndex.value = index;
  }

  return {
    playlist,
    currentIndex,
    currentSong,
    embedUrl,
    embedHeight,
    hasActivePlayback,
    setPlaylist,
    next,
    prev,
    selectSong,
  };
});

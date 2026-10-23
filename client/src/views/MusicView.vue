<script setup>
import { onMounted, ref } from 'vue';
import { api } from '@/api/client';
import { useMusicStore } from '@/stores/music';
import { isValidSpotify, parseSpotify } from '@/utils/spotify';
import { confirmDialog } from '@/stores/confirm';
import AppModal from '@/components/AppModal.vue';

/** KF-11 Music Player: menyimpan tautan Spotify dan memutarnya lewat embed. */
const music = useMusicStore();

const songs = ref([]);
const loading = ref(true);
const saving = ref(false);
const error = ref('');
const showModal = ref(false);
const form = ref({ url: '' });

async function load({ keepCurrent = true } = {}) {
  loading.value = true;
  try {
    songs.value = await api.get('/songs');
    music.setPlaylist(songs.value, { keepCurrent });
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}

function openCreate() {
  form.value = { url: '' };
  error.value = '';
  showModal.value = true;
}

/** Memuat metadata lagu dari oEmbed Spotify (judul & artis terisi otomatis). */
async function fetchMetadata(url) {
  const parsed = parseSpotify(url);
  if (!parsed) return null;
  try {
    const res = await fetch(`https://open.spotify.com/oembed?url=${encodeURIComponent(url.trim())}`);
    if (!res.ok) return null;
    const data = await res.json();
    return {
      title: (data.title || '').trim(),
      artist: (data.author_name || '').trim(),
    };
  } catch {
    return null;
  }
}

async function save() {
  error.value = '';
  const url = form.value.url.trim();
  if (!url) {
    error.value = 'Tautan Spotify wajib diisi.';
    return;
  }
  if (!isValidSpotify(url)) {
    error.value = 'Tautan Spotify tidak valid. Contoh: https://open.spotify.com/track/xxxx';
    return;
  }

  saving.value = true;
  try {
    const meta = await fetchMetadata(url);
    const parsed = parseSpotify(url);
    await api.post('/songs', {
      url,
      title: meta?.title || `Lagu Spotify (${parsed.type})`,
      artist: meta?.artist || '',
    });
    showModal.value = false;
    // Setelah menambah lagu, pilih lagu terbaru supaya langsung diputar.
    await load({ keepCurrent: false });
  } catch (e) {
    error.value = e.message;
  } finally {
    saving.value = false;
  }
}

async function remove(song) {
  const ok = await confirmDialog({
    title: 'Hapus Lagu?',
    message: `Lagu "${song.title}" akan dihapus dari daftar.`,
  });
  if (!ok) return;
  try {
    await api.delete(`/songs/${song.id}`);
    await load();
  } catch (e) {
    error.value = e.message;
  }
}

function playIndex(index) {
  music.selectSong(index);
}

/** Memuat daftar lagu terbaru saat halaman dibuka, tanpa mengubah lagu yang sedang diputar. */
onMounted(() => load());
</script>

<template>
  <div>
    <div class="page-header">
      <div>
        <h2 class="page-title">Music Player</h2>
        <p class="page-subtitle">Lagu Spotify favorit yang menemani suasana website kita.</p>
      </div>
      <button class="btn btn-primary" @click="openCreate">Tambah Lagu</button>
    </div>

    <div v-if="error && !showModal" class="alert alert-error">{{ error }}</div>

    <!-- Pemutar utama -->
    <div class="player card card-static">
      <div v-if="music.embedUrl" class="embed-wrap">
        <iframe
          :key="music.embedUrl"
          :src="music.embedUrl"
          :height="music.embedHeight"
          frameborder="0"
          allow="autoplay; clipboard-write; encrypted-media; fullscreen; picture-in-picture"
          loading="lazy"
          title="Pemutar Spotify"
        />
      </div>

      <div v-else class="player-empty">
        <p class="now-playing">Sedang diputar</p>
        <h3 class="track-title">Belum ada lagu</h3>
        <p class="track-artist">Tambahkan tautan Spotify favorit kalian untuk diputar di sini.</p>
      </div>
    </div>

    <!-- Daftar lagu -->
    <h3 class="block-title">Daftar Lagu ({{ songs.length }})</h3>

    <div v-if="loading" class="empty">Memuat lagu...</div>

    <div v-else-if="songs.length" class="playlist">
      <article
        v-for="(s, i) in songs"
        :key="s.id"
        class="track card"
        :class="{ active: music.currentIndex === i }"
        @click="playIndex(i)"
      >
        <span class="track-index">{{ i + 1 }}</span>
        <div class="track-body">
          <strong>{{ s.title }}</strong>
          <small>{{ s.artist ? `${s.artist} · ` : '' }}ditambahkan {{ s.added_by }}</small>
        </div>
        <span
          v-if="music.currentIndex === i"
          class="track-playing"
          title="Sedang diputar"
        ></span>
        <button class="btn-icon danger" title="Hapus" @click.stop="remove(s)">Hapus</button>
      </article>
    </div>

    <div v-else class="empty card card-static">
      <p>Belum ada lagu. Tambahkan tautan Spotify favorit kalian sebagai latar suasana!</p>
    </div>

    <AppModal v-if="showModal" title="Tambah Lagu" @close="showModal = false">
      <div v-if="error" class="alert alert-error">{{ error }}</div>

      <div class="field">
        <label>Tautan Spotify</label>
        <input
          v-model="form.url"
          class="input"
          type="url"
          placeholder="https://open.spotify.com/track/..."
          @keyup.enter="save"
        />
        <small class="muted">
          Tempel tautan lagu, album, atau playlist dari Spotify (Share, lalu Copy link).
          Judul dan artis akan terisi otomatis.
        </small>
      </div>

      <template #actions>
        <button class="btn btn-ghost" @click="showModal = false">Batal</button>
        <button class="btn btn-primary" :disabled="saving" @click="save">
          {{ saving ? 'Menyimpan...' : 'Simpan' }}
        </button>
      </template>
    </AppModal>
  </div>
</template>

<style scoped>
.player {
  margin-bottom: 1.6rem;
  background: linear-gradient(135deg, rgba(255, 255, 255, 0.95), rgba(240, 230, 255, 0.75));
}

.embed-wrap {
  border-radius: var(--radius-md);
  overflow: hidden;
  box-shadow: var(--shadow-sm);
}

.embed-wrap iframe {
  width: 100%;
  display: block;
  border: 0;
}

.player-empty {
  text-align: center;
  padding: 1.2rem 0;
}

.now-playing {
  font-size: 0.68rem;
  text-transform: uppercase;
  letter-spacing: 0.1em;
  color: var(--text-soft);
}

.track-title {
  font-size: 1.15rem;
  margin: 0.15rem 0;
}

.track-artist {
  font-size: 0.82rem;
  color: var(--text-mid);
}

.block-title {
  font-size: 1rem;
  margin-bottom: 0.8rem;
}

.playlist {
  display: flex;
  flex-direction: column;
  gap: 0.6rem;
}

.track {
  display: flex;
  align-items: center;
  gap: 0.9rem;
  padding: 0.85rem 1.1rem;
  cursor: pointer;
}

.track.active {
  background: linear-gradient(135deg, rgba(255, 228, 238, 0.9), rgba(240, 230, 255, 0.8));
  border-color: var(--pink-300);
}

.track-index {
  width: 26px;
  text-align: center;
  font-size: 0.85rem;
  font-weight: 700;
  color: var(--pink-500);
}

.track-body {
  flex: 1;
  min-width: 0;
}

.track-body strong {
  display: block;
  font-size: 0.92rem;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.track-body small {
  font-size: 0.73rem;
  color: var(--text-soft);
}

.btn-icon.danger {
  width: auto;
  padding: 0 0.9rem;
  border-radius: 999px;
  font-size: 0.78rem;
  font-weight: 600;
  color: #d9534f;
}

.track-playing {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--pink-400);
  box-shadow: 0 0 0 4px rgba(255, 182, 193, 0.28);
}

@media (max-width: 640px) {
  .track {
    gap: 0.6rem;
    padding: 0.75rem 0.85rem;
  }

  .track-title {
    font-size: 1.05rem;
  }

  .btn-icon.danger {
    padding: 0 0.7rem;
    font-size: 0.74rem;
  }
}
</style>

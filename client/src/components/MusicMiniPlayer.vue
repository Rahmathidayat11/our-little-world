<script setup>
import { useMusicStore } from '@/stores/music';

const music = useMusicStore();
</script>

<template>
  <div v-if="music.currentSong" class="mini-player">
    <div class="mini-info">
      <span class="note" aria-hidden="true">
        <svg viewBox="0 0 24 24" width="15" height="15">
          <path
            fill="currentColor"
            d="M12 3v10.55A4 4 0 1014 17V7h4V3h-6z"
          />
        </svg>
      </span>
      <div class="mini-text">
        <strong>{{ music.currentSong.title }}</strong>
        <small v-if="music.currentSong.artist">{{ music.currentSong.artist }}</small>
      </div>
    </div>

    <div class="mini-controls">
      <button class="mini-btn" title="Sebelumnya" aria-label="Lagu sebelumnya" @click="music.prev()">
        <svg viewBox="0 0 24 24" width="14" height="14" aria-hidden="true">
          <path fill="currentColor" d="M6 6h2v12H6zM20 6v12l-9-6z" />
        </svg>
      </button>
      <button class="mini-btn" title="Berikutnya" aria-label="Lagu berikutnya" @click="music.next()">
        <svg viewBox="0 0 24 24" width="14" height="14" aria-hidden="true">
          <path fill="currentColor" d="M16 6h2v12h-2zM4 6l9 6-9 6z" />
        </svg>
      </button>
    </div>
  </div>
</template>

<style scoped>
.mini-player {
  display: flex;
  align-items: center;
  gap: 0.8rem;
  background: rgba(255, 255, 255, 0.85);
  border: 1px solid var(--pink-200);
  border-radius: 999px;
  padding: 0.32rem 0.6rem 0.32rem 0.9rem;
  box-shadow: var(--shadow-sm);
  min-width: 0;
}

.mini-info {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  min-width: 0;
}

.note {
  display: inline-flex;
  color: var(--pink-500);
}

.mini-text {
  display: flex;
  flex-direction: column;
  line-height: 1.2;
  min-width: 0;
}

.mini-text strong {
  font-size: 0.78rem;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 130px;
}

.mini-text small {
  font-size: 0.66rem;
  color: var(--text-soft);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 130px;
}

.mini-controls {
  display: flex;
  align-items: center;
  gap: 0.15rem;
  flex-shrink: 0;
}

.mini-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  color: var(--pink-500);
  border-radius: 50%;
  transition: background 0.2s;
}

.mini-btn:hover {
  background: var(--pink-100);
}

@media (hover: none) {
  .mini-btn {
    width: 44px;
    height: 44px;
  }
}

@media (max-width: 480px) {
  .mini-text { display: none; }
}

@media (max-width: 380px) {
  .note { display: none; }

  .mini-player {
    padding-left: 0.4rem;
  }
}
</style>

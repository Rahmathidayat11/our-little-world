<script setup>
import { ref, watch } from 'vue';

/**
 * Gambar dengan pemuatan bertahap (lazy load) dan efek fade-in.
 *
 * Dipakai untuk semua gambar dari server agar halaman tidak menunggu
 * seluruh foto selesai dimuat sebelum tampil.
 */
const props = defineProps({
  src: { type: String, default: '' },
  alt: { type: String, default: '' },
  /** Pemuatan: 'lazy' menunda sampai mendekati layar, 'eager' langsung muat. */
  loading: { type: String, default: 'lazy' },
});

const loaded = ref(false);
const failed = ref(false);

// Saat sumber berubah (mis. setelah foto diperbarui), ulangi status pemuatan.
watch(
  () => props.src,
  () => {
    loaded.value = false;
    failed.value = false;
  }
);
</script>

<template>
  <span class="app-image" :class="{ 'is-loaded': loaded }">
    <img
      v-if="src && !failed"
      :src="src"
      :alt="alt"
      :loading="loading"
      decoding="async"
      @load="loaded = true"
      @error="failed = true"
    />
    <span v-else-if="failed" class="app-image-fallback" aria-hidden="true">
      <slot name="fallback" />
    </span>
  </span>
</template>

<style scoped>
.app-image {
  display: block;
  width: 100%;
  height: 100%;
  position: relative;
  overflow: hidden;
  background: linear-gradient(135deg, var(--pink-100), var(--purple-100));
}

.app-image img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  opacity: 0;
  transition: opacity 0.35s ease;
}

/* Foto muncul halus setelah selesai dimuat. */
.app-image.is-loaded img {
  opacity: 1;
}

.app-image-fallback {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--pink-300);
}
</style>

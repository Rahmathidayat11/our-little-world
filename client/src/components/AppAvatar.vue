<script setup>
import { computed, ref, watch } from 'vue';
import { userAvatarUrl } from '@/utils/media';

const props = defineProps({
  name: { type: String, default: '' },
  /** Data URL (untuk pratinjau sebelum disimpan). */
  src: { type: String, default: '' },
  /** Id pengguna, dipakai mengambil avatar dari server. */
  userId: { type: [Number, String], default: '' },
  /** Menandakan pengguna punya avatar tanpa perlu tahu isi base64-nya. */
  hasAvatar: { type: [Boolean, Number], default: false },
  size: { type: String, default: 'md' }, // sm | md | lg
});

const initial = computed(() => (props.name ? props.name.trim().charAt(0).toUpperCase() : '?'));

const sizeClass = computed(() => (props.size === 'lg' ? 'avatar-lg' : props.size === 'sm' ? 'avatar-sm' : ''));

/** Sumber gambar: pakai pratinjau bila ada, jika tidak ambil dari server. */
const source = computed(() => {
  if (props.src) return props.src;
  if (props.userId && props.hasAvatar) return userAvatarUrl(props.userId);
  return '';
});

const failed = ref(false);

// Bila sumber berubah (mis. avatar baru diunggah), coba muat lagi.
watch(source, () => {
  failed.value = false;
});
</script>

<template>
  <img
    v-if="source && !failed"
    :src="source"
    :alt="name"
    class="avatar"
    :class="sizeClass"
    loading="lazy"
    decoding="async"
    @error="failed = true"
  />
  <span v-else class="avatar avatar-fallback" :class="sizeClass">{{ initial }}</span>
</template>

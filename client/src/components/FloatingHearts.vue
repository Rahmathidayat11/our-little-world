<script setup>
import { computed } from 'vue';
import { useSeasonStore } from '@/stores/season';
import AppIcon from '@/components/AppIcon.vue';

/**
 * Ornamen melayang di latar yang menyesuaikan musim:
 *   Semi   -> kelopak bunga bermekaran
 *   Panas  -> matahari & bintang terang
 *   Gugur  -> daun berguguran
 *   Dingin -> butiran salju
 * Posisi dan waktu acak dibuat sekali saat komponen dimuat.
 */

// Bentuk ornamen untuk tiap musim (dipilih acak agar terasa alami).
const SHAPES = {
  spring: ['flower', 'tulip', 'heart'],
  summer: ['sun', 'star', 'sparkle'],
  autumn: ['leaf', 'sparkle', 'heart'],
  winter: ['snowflake', 'snow', 'star'],
};

const { season } = useSeasonStore();

const shapes = computed(() => SHAPES[season.activeSeason] || SHAPES.spring);

const items = Array.from({ length: 14 }, (_, i) => ({
  id: i,
  shape: i,
  left: Math.random() * 100,
  delay: Math.random() * 12,
  duration: 12 + Math.random() * 10,
  size: 12 + Math.random() * 18,
  opacity: 0.2 + Math.random() * 0.28,
}));

/** Memetakan setiap ornamen ke salah satu bentuk musim yang tersedia. */
function shapeFor(index) {
  const list = shapes.value;
  return list[index % list.length];
}
</script>

<template>
  <div class="ornament-layer" aria-hidden="true">
    <span
      v-for="o in items"
      :key="o.id"
      class="ornament"
      :style="{
        left: o.left + '%',
        animationDelay: o.delay + 's',
        animationDuration: o.duration + 's',
        width: o.size + 'px',
        height: o.size + 'px',
        opacity: o.opacity,
      }"
    >
      <AppIcon :name="shapeFor(o.shape)" size="100%" />
    </span>
  </div>
</template>

<style scoped>
.ornament-layer {
  position: fixed;
  inset: 0;
  pointer-events: none;
  overflow: hidden;
  z-index: 0;
}

.ornament {
  position: absolute;
  bottom: -40px;
  display: block;
  color: var(--ornament, var(--pink-300));
  animation-name: rise;
  animation-timing-function: linear;
  animation-iteration-count: infinite;
  transition: color 0.6s ease;
}

@keyframes rise {
  0% {
    transform: translateY(0) rotate(0deg);
  }
  100% {
    transform: translateY(-112vh) rotate(360deg);
  }
}

/* Kurangi beban animasi di ponsel */
@media (max-width: 640px) {
  .ornament:nth-child(n + 8) {
    display: none;
  }
}

@media (prefers-reduced-motion: reduce) {
  .ornament {
    animation: none;
    display: none;
  }
}
</style>

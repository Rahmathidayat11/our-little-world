<script setup>
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { TARGET_DATE } from '@/utils/date';

/** KF-03 Countdown: hitung mundur ke tanggal tujuan. */
const remaining = ref({ days: 0, hours: 0, minutes: 0, seconds: 0 });
const passed = ref(false);
let timer = null;

function update() {
  const now = Date.now();
  const diff = TARGET_DATE.getTime() - now;

  if (diff <= 0) {
    passed.value = true;
    remaining.value = { days: 0, hours: 0, minutes: 0, seconds: 0 };
    return;
  }

  passed.value = false;
  remaining.value = {
    days: Math.floor(diff / 86400000),
    hours: Math.floor((diff / 3600000) % 24),
    minutes: Math.floor((diff / 60000) % 60),
    seconds: Math.floor((diff / 1000) % 60),
  };
}

onMounted(() => {
  update();
  timer = setInterval(update, 1000);
});

onUnmounted(() => clearInterval(timer));

const units = computed(() => [
  { label: 'Hari', value: remaining.value.days },
  { label: 'Jam', value: remaining.value.hours },
  { label: 'Menit', value: remaining.value.minutes },
  { label: 'Detik', value: remaining.value.seconds },
]);

const pad = (n) => String(n).padStart(2, '0');
</script>

<template>
  <div class="countdown card card-static">
    <p class="cd-label">Hitung mundur</p>

    <div v-if="passed" class="cd-passed">
      <span class="script">Hari yang kita tunggu telah tiba!</span>
    </div>

    <div v-else class="cd-grid">
      <div v-for="unit in units" :key="unit.label" class="cd-unit">
        <span class="cd-value">{{ unit.label === 'Hari' ? unit.value : pad(unit.value) }}</span>
        <span class="cd-name">{{ unit.label }}</span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.countdown {
  background: linear-gradient(135deg, rgba(255, 255, 255, 0.92), rgba(240, 230, 255, 0.85));
  text-align: center;
}

.cd-label {
  font-size: 0.85rem;
  font-weight: 600;
  color: var(--text-mid);
  margin-bottom: 1rem;
  letter-spacing: 0.03em;
}

.cd-grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 0.7rem;
}

.cd-unit {
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 0.85rem 0.4rem;
  border-radius: var(--radius-md);
  background: rgba(255, 255, 255, 0.75);
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.9);
}

.cd-value {
  font-size: 1.75rem;
  font-weight: 700;
  background: linear-gradient(135deg, var(--pink-500), var(--purple-300));
  -webkit-background-clip: text;
  background-clip: text;
  color: transparent;
  font-variant-numeric: tabular-nums;
  line-height: 1.1;
}

.cd-name {
  font-size: 0.7rem;
  color: var(--text-soft);
  text-transform: uppercase;
  letter-spacing: 0.08em;
  margin-top: 0.2rem;
}

.cd-passed {
  font-size: 1.5rem;
  color: var(--pink-500);
  padding: 0.8rem 0;
}

@media (max-width: 480px) {
  .cd-value { font-size: 1.35rem; }
}

@media (max-width: 380px) {
  .cd-grid {
    gap: 0.4rem;
  }

  .cd-unit {
    padding: 0.7rem 0.25rem;
  }

  .cd-value {
    font-size: 1.2rem;
  }

  .cd-name {
    font-size: 0.62rem;
    letter-spacing: 0.05em;
  }
}
</style>

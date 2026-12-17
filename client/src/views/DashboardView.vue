<script setup>
import { computed, onMounted, ref } from 'vue';
import { RouterLink } from 'vue-router';
import { api } from '@/api/client';
import { useAuthStore } from '@/stores/auth';
import { formatDate, greeting, relativeLabel } from '@/utils/date';
import { memoryPhotoUrl } from '@/utils/media';
import CountdownTimer from '@/components/CountdownTimer.vue';
import AppAvatar from '@/components/AppAvatar.vue';
import AppImage from '@/components/AppImage.vue';
import AppIcon from '@/components/AppIcon.vue';

const auth = useAuthStore();
const data = ref(null);
const loading = ref(true);
const error = ref('');

const displayName = computed(() => auth.user?.display_name || auth.user?.username || 'Sayang');
const today = computed(() =>
  new Date().toLocaleDateString('id-ID', {
    weekday: 'long',
    day: 'numeric',
    month: 'long',
    year: 'numeric',
  })
);

const stats = computed(() => {
  if (!data.value) return [];
  const c = data.value.counts;
  return [
    { label: 'Kenangan', value: c.memories, icon: 'photo', route: 'memories' },
    { label: 'Surat Cinta', value: c.letters, icon: 'heart', route: 'letters' },
    { label: 'Open When', value: c.open_when, icon: 'gift', route: 'open-when' },
    { label: 'Aktivitas', value: `${c.activities_done}/${c.activities}`, icon: 'check', route: 'activities' },
    { label: 'Tanggal Penting', value: c.important_dates, icon: 'calendar', route: 'dates' },
    { label: 'Kejutan', value: c.surprises, icon: 'star', route: 'surprise' },
  ];
});

onMounted(async () => {
  try {
    data.value = await api.get('/dashboard');
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
});
</script>

<template>
  <div>
    <div class="hero card card-static">
      <div class="hero-text">
        <p class="hero-greet">{{ greeting() }},</p>
        <h2 class="hero-name script">{{ displayName }}</h2>
        <p class="hero-date">{{ today }}</p>
        <p class="hero-quote">
          "Setiap hari bersamamu adalah halaman baru di dunia kecil kita."
        </p>
      </div>
      <div class="hero-avatars">
        <AppAvatar
          v-for="p in data?.partners || []"
          :key="p.id"
          :name="p.display_name"
          :user-id="p.id"
          :has-avatar="p.has_avatar"
          size="lg"
          class="float"
        />
      </div>
    </div>

    <CountdownTimer class="mt-2" />

    <div v-if="error" class="alert alert-error mt-2">{{ error }}</div>

    <h3 class="section-title">Fitur Kita</h3>
    <div class="grid grid-3">
      <RouterLink v-for="s in stats" :key="s.label" :to="{ name: s.route }" class="stat card">
        <span class="stat-icon"><AppIcon :name="s.icon" :size="26" /></span>
        <span class="stat-value">{{ s.value }}</span>
        <span class="stat-label">{{ s.label }}</span>
      </RouterLink>
    </div>

    <div class="two-col mt-2">
      <div class="card card-static">
        <h3 class="block-title">Tanggal Penting Berikutnya</h3>
        <div v-if="data?.upcomingDates?.length" class="list">
          <div v-for="d in data.upcomingDates" :key="d.id" class="list-item">
            <div>
              <strong>{{ d.title }}</strong>
              <small>{{ formatDate(d.date) }}</small>
            </div>
            <span class="chip chip-purple">{{ relativeLabel(d.date) }}</span>
          </div>
        </div>
        <p v-else class="empty">Belum ada tanggal penting. <RouterLink :to="{ name: 'dates' }">Tambahkan</RouterLink></p>
      </div>

      <div class="card card-static">
        <h3 class="block-title">Kejutan Menanti</h3>
        <div v-if="data?.upcomingSurprises?.length" class="list">
          <div v-for="s in data.upcomingSurprises" :key="s.id" class="list-item">
            <div>
              <strong>{{ s.title }}</strong>
              <small>Muncul {{ formatDate(s.reveal_date) }}</small>
            </div>
            <span class="chip chip-peach">{{ relativeLabel(s.reveal_date) }}</span>
          </div>
        </div>
        <p v-else class="empty">Belum ada kejutan terjadwal.</p>
      </div>
    </div>

    <div class="card card-static mt-2">
      <div class="row-between mb-1">
        <h3 class="block-title">Kenangan Terbaru</h3>
        <RouterLink :to="{ name: 'memories' }" class="btn btn-soft btn-sm">Lihat semua</RouterLink>
      </div>
      <div v-if="data?.recentMemories?.length" class="mem-grid">
        <RouterLink
          v-for="m in data.recentMemories"
          :key="m.id"
          :to="{ name: 'memories' }"
          class="mem-mini"
        >
          <AppImage v-if="m.has_photo" :src="memoryPhotoUrl(m.id)" :alt="m.title">
            <template #fallback>
              <AppIcon name="photo" :size="30" />
            </template>
          </AppImage>
          <div v-else class="mem-placeholder" aria-hidden="true">
            <AppIcon name="photo" :size="30" />
          </div>
          <div class="mem-mini-body">
            <strong>{{ m.title }}</strong>
            <small>{{ formatDate(m.memory_date) }}</small>
          </div>
        </RouterLink>
      </div>
      <p v-else class="empty">
        <span class="empty-emoji"><AppIcon name="photo" :size="34" /></span>
        Belum ada kenangan tersimpan.
      </p>
    </div>
  </div>
</template>

<style scoped>
.hero {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1.5rem;
  background: linear-gradient(135deg, rgba(255, 255, 255, 0.95), rgba(255, 228, 238, 0.85));
  flex-wrap: wrap;
}

.hero-greet {
  font-size: 0.95rem;
  color: var(--text-mid);
}

.hero-name {
  font-size: 2.4rem;
  background: linear-gradient(135deg, var(--pink-500), var(--purple-300));
  -webkit-background-clip: text;
  background-clip: text;
  color: transparent;
  line-height: 1.15;
}

.hero-date {
  font-size: 0.85rem;
  color: var(--text-mid);
  margin-top: 0.3rem;
}

.hero-quote {
  font-size: 0.85rem;
  color: var(--text-soft);
  font-style: italic;
  margin-top: 0.8rem;
  max-width: 380px;
}

.hero-avatars {
  display: flex;
  gap: 0.6rem;
}

.section-title {
  font-size: 1.15rem;
  margin: 1.8rem 0 0.9rem;
}

.stat {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.25rem;
  padding: 1.2rem 1rem;
  text-align: center;
}

.stat-icon {
  display: inline-flex;
  color: var(--pink-400);
}

.stat-value {
  font-size: 1.6rem;
  font-weight: 700;
  color: var(--pink-500);
  line-height: 1.1;
}

.stat-label {
  font-size: 0.78rem;
  color: var(--text-mid);
  font-weight: 600;
}

.two-col {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
  gap: 1.1rem;
}

.block-title {
  font-size: 1rem;
  margin-bottom: 0.8rem;
}

.list {
  display: flex;
  flex-direction: column;
  gap: 0.55rem;
}

.list-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.6rem;
  padding: 0.55rem 0.75rem;
  background: var(--pink-50);
  border-radius: var(--radius-sm);
}

.list-item strong {
  display: block;
  font-size: 0.87rem;
}

.list-item small {
  font-size: 0.72rem;
  color: var(--text-soft);
}

.mem-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
  gap: 0.8rem;
}

.mem-mini {
  border-radius: var(--radius-md);
  overflow: hidden;
  background: var(--white);
  box-shadow: var(--shadow-sm);
  transition: transform 0.25s ease, box-shadow 0.25s ease;
}

.mem-mini:hover {
  transform: translateY(-3px);
  box-shadow: var(--shadow-md);
}

.mem-mini img,
.mem-mini :deep(.app-image),
.mem-placeholder {
  width: 100%;
  height: 105px;
  object-fit: cover;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 1.8rem;
  background: linear-gradient(135deg, var(--pink-100), var(--purple-100));
}

.mem-mini-body {
  padding: 0.5rem 0.65rem 0.65rem;
}

.mem-mini-body strong {
  display: block;
  font-size: 0.8rem;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.mem-mini-body small {
  font-size: 0.68rem;
  color: var(--text-soft);
}

@media (max-width: 640px) {
  .two-col {
    grid-template-columns: 1fr;
    gap: 0.9rem;
  }

  .hero {
    gap: 1rem;
  }

  .hero-name {
    font-size: 1.9rem;
  }

  .hero-avatars {
    gap: 0.4rem;
  }

  .section-title {
    font-size: 1.05rem;
    margin: 1.4rem 0 0.75rem;
  }

  /* List-item menumpuk agar judul panjang tidak terpotong */
  .list-item {
    flex-direction: column;
    align-items: flex-start;
    gap: 0.35rem;
  }
}

@media (max-width: 380px) {
  .hero-name {
    font-size: 1.65rem;
  }

  .hero-quote {
    font-size: 0.8rem;
  }
}
</style>

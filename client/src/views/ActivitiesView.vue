<script setup>
import { computed, onMounted, ref } from 'vue';
import { api } from '@/api/client';
import { formatDate } from '@/utils/date';
import { confirmDialog } from '@/stores/confirm';
import AppModal from '@/components/AppModal.vue';
import AppIcon from '@/components/AppIcon.vue';

/** KF-08 Shared Activities: daftar aktivitas bersama yang bisa ditandai selesai. */
const activities = ref([]);
const loading = ref(true);
const saving = ref(false);
const error = ref('');
const filter = ref('semua'); // semua | belum | selesai

const showModal = ref(false);
const editingId = ref(null);
const form = ref({ title: '', description: '' });

const doneCount = computed(() => activities.value.filter((a) => a.done).length);
const progress = computed(() =>
  activities.value.length ? Math.round((doneCount.value / activities.value.length) * 100) : 0
);

const filtered = computed(() => {
  if (filter.value === 'belum') return activities.value.filter((a) => !a.done);
  if (filter.value === 'selesai') return activities.value.filter((a) => a.done);
  return activities.value;
});

async function load() {
  loading.value = true;
  try {
    activities.value = await api.get('/activities');
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}

function openCreate() {
  editingId.value = null;
  form.value = { title: '', description: '' };
  error.value = '';
  showModal.value = true;
}

function openEdit(activity) {
  editingId.value = activity.id;
  form.value = { title: activity.title, description: activity.description || '' };
  error.value = '';
  showModal.value = true;
}

async function save() {
  error.value = '';
  if (!form.value.title.trim()) {
    error.value = 'Nama aktivitas wajib diisi.';
    return;
  }

  saving.value = true;
  try {
    if (editingId.value) {
      await api.put(`/activities/${editingId.value}`, form.value);
    } else {
      await api.post('/activities', form.value);
    }
    showModal.value = false;
    await load();
  } catch (e) {
    error.value = e.message;
  } finally {
    saving.value = false;
  }
}

async function toggle(activity) {
  try {
    // Endpoint toggle sudah mengembalikan baris terbaru — cukup ganti satu item
    // di daftar, tidak perlu memuat ulang seluruh aktivitas.
    const updated = await api.patch(`/activities/${activity.id}/toggle`, {});
    const index = activities.value.findIndex((a) => a.id === activity.id);
    if (index !== -1) activities.value[index] = updated;
    return updated;
  } catch (e) {
    error.value = e.message;
  }
}

async function remove(activity) {
  const ok = await confirmDialog({
    title: 'Hapus Aktivitas?',
    message: `Aktivitas "${activity.title}" akan dihapus selamanya.`,
  });
  if (!ok) return;
  try {
    await api.delete(`/activities/${activity.id}`);
    activities.value = activities.value.filter((a) => a.id !== activity.id);
  } catch (e) {
    error.value = e.message;
  }
}

onMounted(load);
</script>

<template>
  <div>
    <div class="page-header">
      <div>
        <h2 class="page-title">Shared Activities</h2>
        <p class="page-subtitle">Daftar hal seru yang ingin kita lakukan bersama.</p>
      </div>
      <button class="btn btn-primary" @click="openCreate">Tambah Aktivitas</button>
    </div>

    <div v-if="error" class="alert alert-error">{{ error }}</div>

    <div class="progress-card card card-static">
      <div class="row-between">
        <span class="progress-label">Progres kita</span>
        <span class="progress-count">{{ doneCount }} / {{ activities.length }} selesai</span>
      </div>
      <div class="progress-bar">
        <div class="progress-fill" :style="{ width: progress + '%' }" />
      </div>
      <p class="progress-percent">{{ progress }}% tercapai</p>
    </div>

    <div class="filters">
      <button class="filter-chip" :class="{ active: filter === 'semua' }" @click="filter = 'semua'">
        Semua ({{ activities.length }})
      </button>
      <button class="filter-chip" :class="{ active: filter === 'belum' }" @click="filter = 'belum'">
        Belum ({{ activities.length - doneCount }})
      </button>
      <button class="filter-chip" :class="{ active: filter === 'selesai' }" @click="filter = 'selesai'">
        Selesai ({{ doneCount }})
      </button>
    </div>

    <div v-if="loading" class="empty">Memuat aktivitas...</div>

    <div v-else-if="filtered.length" class="activity-list">
      <article
        v-for="a in filtered"
        :key="a.id"
        class="activity card"
        :class="{ done: a.done }"
      >
        <button
          class="check"
          :class="{ checked: a.done }"
          :aria-label="a.done ? 'Tandai belum selesai' : 'Tandai selesai'"
          :aria-pressed="a.done"
          @click="toggle(a)"
        >
          <AppIcon v-if="a.done" name="check" :size="16" />
        </button>

        <div class="activity-body">
          <h3 :class="{ strikethrough: a.done }">{{ a.title }}</h3>
          <p v-if="a.description" class="activity-desc">{{ a.description }}</p>
          <p v-if="a.done && a.done_at" class="activity-meta">
            <AppIcon name="check" :size="13" /> Diselesaikan oleh {{ a.done_by_name || a.author_name }} · {{ formatDate(a.done_at) }}
          </p>
        </div>

        <div class="activity-actions">
          <button class="btn-icon" title="Ubah" @click="openEdit(a)">
            <svg viewBox="0 0 24 24" width="15" height="15" aria-hidden="true">
              <path fill="currentColor" d="M3 17.25V21h3.75L17.81 9.94l-3.75-3.75L3 17.25zM20.71 7.04a1 1 0 000-1.41l-2.34-2.34a1 1 0 00-1.41 0l-1.83 1.83 3.75 3.75 1.83-1.83z" />
            </svg>
          </button>
          <button class="btn-icon danger" title="Hapus" @click="remove(a)">
            <svg viewBox="0 0 24 24" width="15" height="15" aria-hidden="true">
              <path fill="currentColor" d="M6 19a2 2 0 002 2h8a2 2 0 002-2V7H6v12zM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4z" />
            </svg>
          </button>
        </div>
      </article>
    </div>

    <div v-else class="empty card card-static">
      <p>Belum ada aktivitas{{ filter !== 'semua' ? ' di kategori ini' : '' }}. Yuk buat rencana bersama!</p>
    </div>

    <AppModal
      v-if="showModal"
      :title="editingId ? 'Ubah Aktivitas' : 'Tambah Aktivitas'"
      @close="showModal = false"
    >
      <div v-if="error" class="alert alert-error">{{ error }}</div>

      <div class="field">
        <label>Nama Aktivitas</label>
        <input v-model="form.title" class="input" type="text" placeholder="Contoh: Nonton film bareng" />
      </div>

      <div class="field">
        <label>Deskripsi (opsional)</label>
        <textarea v-model="form.description" class="textarea" placeholder="Detail aktivitas..." />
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
.progress-card {
  margin-bottom: 1.3rem;
}

.progress-label {
  font-weight: 700;
  font-size: 0.9rem;
}

.progress-count {
  font-size: 0.82rem;
  color: var(--pink-500);
  font-weight: 600;
}

.progress-bar {
  height: 11px;
  background: var(--pink-100);
  border-radius: 999px;
  overflow: hidden;
  margin-top: 0.7rem;
}

.progress-fill {
  height: 100%;
  background: linear-gradient(90deg, var(--pink-400), var(--purple-300));
  border-radius: 999px;
  transition: width 0.5s cubic-bezier(0.34, 1.56, 0.64, 1);
}

.progress-percent {
  font-size: 0.76rem;
  color: var(--text-soft);
  margin-top: 0.45rem;
  text-align: right;
}

.filters {
  display: flex;
  gap: 0.5rem;
  flex-wrap: wrap;
  margin-bottom: 1.2rem;
}

.filter-chip {
  padding: 0.42rem 0.9rem;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.8);
  border: 1.5px solid var(--pink-200);
  font-size: 0.8rem;
  font-weight: 600;
  color: var(--text-mid);
  transition: all 0.22s ease;
}

.filter-chip.active {
  background: linear-gradient(135deg, var(--pink-400), var(--purple-300));
  color: var(--white);
  border-color: transparent;
}

.activity-list {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.activity {
  display: flex;
  align-items: flex-start;
  gap: 0.9rem;
  padding: 1rem 1.15rem;
}

.activity.done {
  background: rgba(216, 245, 236, 0.5);
  border-color: rgba(216, 245, 236, 0.9);
}

.check {
  width: 26px;
  height: 26px;
  flex-shrink: 0;
  border-radius: 50%;
  border: 2px solid var(--pink-300);
  color: var(--white);
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.25s ease;
  margin-top: 2px;
  position: relative;
  -webkit-tap-highlight-color: transparent;
}

/* Perbesar area sentuh menjadi 44x44 px tanpa mengubah ukuran visual */
.check::after {
  content: '';
  position: absolute;
  inset: -9px;
}

.check:hover {
  border-color: var(--pink-500);
  transform: scale(1.1);
}

.check.checked {
  background: linear-gradient(135deg, #4dd0a7, #3a9c85);
  border-color: transparent;
}

.activity-body {
  flex: 1;
  min-width: 0;
}

.activity-body h3 {
  font-size: 0.98rem;
}

.strikethrough {
  text-decoration: line-through;
  color: var(--text-soft);
}

.activity-desc {
  font-size: 0.83rem;
  color: var(--text-mid);
  margin-top: 0.25rem;
  line-height: 1.55;
}

.activity-meta {
  font-size: 0.73rem;
  color: #3a9c85;
  font-weight: 600;
  margin-top: 0.4rem;
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
}

.activity-actions {
  display: flex;
  gap: 0.3rem;
  flex-shrink: 0;
}

.btn-icon.danger {
  color: #d9534f;
}

@media (max-width: 640px) {
  .activity {
    gap: 0.6rem;
    padding: 0.85rem 0.9rem;
  }

  .filter-chip {
    font-size: 0.76rem;
    padding: 0.38rem 0.75rem;
  }
}
</style>

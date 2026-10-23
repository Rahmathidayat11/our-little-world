<script setup>
import { computed, onMounted, ref } from 'vue';
import { api } from '@/api/client';
import { daysUntil, formatDate, relativeLabel, todayISO } from '@/utils/date';
import { confirmDialog } from '@/stores/confirm';
import AppModal from '@/components/AppModal.vue';
import AppIcon from '@/components/AppIcon.vue';

/** KF-09 Important Dates: ulang tahun, hari jadi, tanggal pertemuan. */
const TYPES = [
  { value: 'ulang-tahun', label: 'Ulang Tahun', icon: 'cake', color: 'chip' },
  { value: 'hari-jadi', label: 'Hari Jadi', icon: 'ring', color: 'chip-purple' },
  { value: 'pertemuan', label: 'Hari Pertemuan', icon: 'sparkle', color: 'chip-peach' },
  { value: 'liburan', label: 'Liburan', icon: 'plane', color: 'chip-mint' },
  { value: 'lainnya', label: 'Lainnya', icon: 'pin', color: 'chip' },
];

const dates = ref([]);
const loading = ref(true);
const saving = ref(false);
const error = ref('');

const showModal = ref(false);
const editingId = ref(null);
const form = ref({
  title: '',
  date: todayISO(),
  type: 'lainnya',
  recurring: 1,
  note: '',
});

function meta(value) {
  return TYPES.find((t) => t.value === value) || TYPES[TYPES.length - 1];
}

/** Tanggal berikutnya yang akan datang (memperhitungkan tanggal berulang tahunan). */
function nextOccurrence(item) {
  if (!item.recurring) return new Date(item.date);

  const base = new Date(item.date);
  const now = new Date();
  now.setHours(0, 0, 0, 0);

  const candidate = new Date(now.getFullYear(), base.getMonth(), base.getDate());
  if (candidate < now) candidate.setFullYear(candidate.getFullYear() + 1);
  return candidate;
}

const sorted = computed(() =>
  [...dates.value].sort((a, b) => nextOccurrence(a) - nextOccurrence(b))
);

const upcoming = computed(() => sorted.value.filter((d) => daysUntil(nextOccurrence(d)) >= 0));

async function load() {
  loading.value = true;
  try {
    dates.value = await api.get('/important-dates');
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}

function openCreate() {
  editingId.value = null;
  form.value = { title: '', date: todayISO(), type: 'lainnya', recurring: 1, note: '' };
  error.value = '';
  showModal.value = true;
}

function openEdit(item) {
  editingId.value = item.id;
  form.value = {
    title: item.title,
    date: item.date,
    type: item.type,
    recurring: item.recurring,
    note: item.note || '',
  };
  error.value = '';
  showModal.value = true;
}

async function save() {
  error.value = '';
  if (!form.value.title.trim() || !form.value.date) {
    error.value = 'Nama dan tanggal wajib diisi.';
    return;
  }

  saving.value = true;
  try {
    if (editingId.value) {
      await api.put(`/important-dates/${editingId.value}`, form.value);
    } else {
      await api.post('/important-dates', form.value);
    }
    showModal.value = false;
    await load();
  } catch (e) {
    error.value = e.message;
  } finally {
    saving.value = false;
  }
}

async function remove(item) {
  const ok = await confirmDialog({
    title: 'Hapus Tanggal?',
    message: `Tanggal "${item.title}" akan dihapus selamanya.`,
  });
  if (!ok) return;
  try {
    await api.delete(`/important-dates/${item.id}`);
    dates.value = dates.value.filter((d) => d.id !== item.id);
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
        <h2 class="page-title">Important Dates</h2>
        <p class="page-subtitle">Tanggal-tanggal istimewa yang tidak boleh kita lupakan.</p>
      </div>
      <button class="btn btn-primary" @click="openCreate">
        <AppIcon name="calendar" :size="16" />
        Tambah Tanggal
      </button>
    </div>

    <div v-if="error" class="alert alert-error">{{ error }}</div>

    <div v-if="loading" class="empty">Memuat tanggal...</div>

    <template v-else>
      <div v-if="upcoming.length" class="next-card card card-static">
        <span class="next-icon float"><AppIcon :name="meta(upcoming[0].type).icon" :size="42" /></span>
        <div class="next-body">
          <p class="next-label">Yang paling dekat</p>
          <h3>{{ upcoming[0].title }}</h3>
          <p class="next-date">
            {{ formatDate(nextOccurrence(upcoming[0])) }} · {{ relativeLabel(nextOccurrence(upcoming[0])) }}
          </p>
        </div>
      </div>

      <div v-if="sorted.length" class="grid grid-2">
        <article v-for="d in sorted" :key="d.id" class="date-card card">
          <div class="date-card-head">
            <span class="chip" :class="meta(d.type).color">
              <AppIcon :name="meta(d.type).icon" :size="13" />
              {{ meta(d.type).label }}
            </span>
            <div class="date-card-actions">
              <button class="btn-icon" title="Ubah" @click="openEdit(d)">
                <AppIcon name="edit" :size="15" />
              </button>
              <button class="btn-icon danger" title="Hapus" @click="remove(d)">
                <AppIcon name="trash" :size="15" />
              </button>
            </div>
          </div>

          <h3>{{ d.title }}</h3>
          <p class="date-value">
            <AppIcon name="calendar" :size="14" />
            {{ formatDate(nextOccurrence(d)) }}
          </p>
          <p v-if="d.note" class="date-note">{{ d.note }}</p>

          <div class="date-footer">
            <span class="days-badge">{{ relativeLabel(nextOccurrence(d)) }}</span>
            <span v-if="d.recurring" class="chip chip-mint">
              <AppIcon name="repeat" :size="13" />
              Setiap tahun
            </span>
          </div>
        </article>
      </div>

      <div v-else class="empty card card-static">
        <span class="empty-emoji"><AppIcon name="calendar" :size="34" /></span>
        <p>Belum ada tanggal penting. Tambahkan tanggal istimewa kalian!</p>
      </div>
    </template>

    <AppModal
      v-if="showModal"
      :title="editingId ? 'Ubah Tanggal' : 'Tambah Tanggal Penting'"
      @close="showModal = false"
    >
      <div v-if="error" class="alert alert-error">{{ error }}</div>

      <div class="field">
        <label>Nama Tanggal</label>
        <input v-model="form.title" class="input" type="text" placeholder="Contoh: Ulang tahun kamu" />
      </div>

      <div class="field">
        <label>Tanggal</label>
        <input v-model="form.date" class="input" type="date" />
      </div>

      <div class="field">
        <label>Jenis</label>
        <select v-model="form.type" class="select">
          <option v-for="t in TYPES" :key="t.value" :value="t.value">
            {{ t.label }}
          </option>
        </select>
      </div>

      <div class="field">
        <label>Catatan (opsional)</label>
        <textarea v-model="form.note" class="textarea" placeholder="Catatan tambahan..." />
      </div>

      <label class="checkbox">
        <input v-model="form.recurring" type="checkbox" :true-value="1" :false-value="0" />
        <span>Ulangi setiap tahun</span>
      </label>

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
.next-card {
  display: flex;
  align-items: center;
  gap: 1.1rem;
  background: linear-gradient(135deg, rgba(255, 255, 255, 0.95), rgba(255, 228, 238, 0.85));
  margin-bottom: 1.4rem;
}

.next-icon {
  display: inline-flex;
  color: var(--pink-400);
}

.next-label {
  font-size: 0.72rem;
  text-transform: uppercase;
  letter-spacing: 0.1em;
  color: var(--text-soft);
}

.next-body h3 {
  font-size: 1.25rem;
  margin: 0.15rem 0;
}

.next-date {
  font-size: 0.84rem;
  color: var(--pink-500);
  font-weight: 600;
}

.date-card-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  margin-bottom: 0.7rem;
}

.date-card-actions {
  display: flex;
  gap: 0.3rem;
  opacity: 0;
  transition: opacity 0.25s;
}

.date-card:hover .date-card-actions {
  opacity: 1;
}

/* Perangkat sentuh tidak punya hover: tombol harus selalu terlihat */
@media (hover: none) {
  .date-card-actions {
    opacity: 1;
  }
}

.btn-icon.danger {
  color: #d9534f;
}

.date-card h3 {
  font-size: 1.05rem;
  margin-bottom: 0.3rem;
}

.date-value {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  font-size: 0.84rem;
  color: var(--text-mid);
  font-weight: 600;
}

.date-note {
  font-size: 0.82rem;
  color: var(--text-soft);
  margin-top: 0.4rem;
  line-height: 1.55;
}

.date-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  margin-top: 0.9rem;
  padding-top: 0.75rem;
  border-top: 1.5px dashed var(--pink-100);
  flex-wrap: wrap;
}

.days-badge {
  font-size: 0.82rem;
  font-weight: 700;
  color: var(--pink-500);
}

.checkbox {
  display: flex;
  align-items: center;
  gap: 0.55rem;
  font-size: 0.85rem;
  color: var(--text-mid);
  cursor: pointer;
}

.checkbox input {
  width: 17px;
  height: 17px;
  accent-color: var(--pink-400);
  cursor: pointer;
}
</style>

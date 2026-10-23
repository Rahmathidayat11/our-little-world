<script setup>
import { computed, onMounted, ref } from 'vue';
import { api } from '@/api/client';
import { formatDateTime } from '@/utils/date';
import { confirmDialog } from '@/stores/confirm';
import AppModal from '@/components/AppModal.vue';
import AppIcon from '@/components/AppIcon.vue';

/** KF-06 Open When: pesan berdasarkan kondisi tertentu. */
const CATEGORIES = [
  { value: 'sedih', label: 'Ketika Aku Sedih', icon: 'heart', color: 'chip-purple' },
  { value: 'rindu', label: 'Ketika Aku Rindu', icon: 'mail', color: 'chip' },
  { value: 'semangat', label: 'Ketika Butuh Semangat', icon: 'party', color: 'chip-peach' },
  { value: 'marah', label: 'Ketika Aku Marah', icon: 'star', color: 'chip-purple' },
  { value: 'takut', label: 'Ketika Aku Takut', icon: 'lock', color: 'chip-mint' },
  { value: 'bahagia', label: 'Ketika Aku Bahagia', icon: 'sparkle', color: 'chip' },
  { value: 'sakit', label: 'Ketika Aku Sakit', icon: 'heart', color: 'chip-mint' },
  { value: 'lainnya', label: 'Kondisi Lainnya', icon: 'star', color: 'chip-peach' },
];

const messages = ref([]);
const loading = ref(true);
const saving = ref(false);
const error = ref('');
const activeCategory = ref('semua');

const showModal = ref(false);
const showReader = ref(false);
const editingId = ref(null);
const activeMessage = ref(null);
const form = ref({ category: 'sedih', title: '', content: '' });

function meta(value) {
  return CATEGORIES.find((c) => c.value === value) || CATEGORIES[CATEGORIES.length - 1];
}

const filtered = computed(() => {
  if (activeCategory.value === 'semua') return messages.value;
  return messages.value.filter((m) => m.category === activeCategory.value);
});

const availableCategories = computed(() => {
  const used = new Set(messages.value.map((m) => m.category));
  return CATEGORIES.filter((c) => used.has(c.value));
});

async function load() {
  loading.value = true;
  try {
    messages.value = await api.get('/open-when');
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}

function openCreate() {
  editingId.value = null;
  form.value = { category: 'sedih', title: '', content: '' };
  error.value = '';
  showModal.value = true;
}

function openEdit(message) {
  editingId.value = message.id;
  form.value = {
    category: message.category,
    title: message.title,
    content: message.content,
  };
  error.value = '';
  showReader.value = false;
  showModal.value = true;
}

function openReader(message) {
  activeMessage.value = message;
  showReader.value = true;
}

async function save() {
  error.value = '';
  if (!form.value.title.trim() || !form.value.content.trim()) {
    error.value = 'Judul dan isi pesan wajib diisi.';
    return;
  }

  saving.value = true;
  try {
    if (editingId.value) {
      await api.put(`/open-when/${editingId.value}`, form.value);
    } else {
      await api.post('/open-when', form.value);
    }
    showModal.value = false;
    await load();
  } catch (e) {
    error.value = e.message;
  } finally {
    saving.value = false;
  }
}

async function remove(message) {
  const ok = await confirmDialog({
    title: 'Hapus Pesan?',
    message: `Pesan "${message.title}" akan dihapus selamanya.`,
  });
  if (!ok) return;
  try {
    await api.delete(`/open-when/${message.id}`);
    messages.value = messages.value.filter((m) => m.id !== message.id);
    showReader.value = false;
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
        <h2 class="page-title">Open When</h2>
        <p class="page-subtitle">Pesan yang bisa dibuka saat kondisi hati tertentu.</p>
      </div>
      <button class="btn btn-primary" @click="openCreate">
        <AppIcon name="mail" :size="16" />
        Tambah Pesan
      </button>
    </div>

    <div v-if="error && !showModal" class="alert alert-error">{{ error }}</div>

    <div class="filters">
      <button
        class="filter-chip"
        :class="{ active: activeCategory === 'semua' }"
        @click="activeCategory = 'semua'"
      >
        Semua ({{ messages.length }})
      </button>
      <button
        v-for="c in availableCategories"
        :key="c.value"
        class="filter-chip"
        :class="{ active: activeCategory === c.value }"
        @click="activeCategory = c.value"
      >
        <AppIcon :name="c.icon" :size="14" />
        {{ c.label }}
      </button>
    </div>

    <div v-if="loading" class="empty">Memuat pesan...</div>

    <div v-else-if="filtered.length" class="grid grid-3">
      <article
        v-for="m in filtered"
        :key="m.id"
        class="envelope card"
        @click="openReader(m)"
      >
        <span class="envelope-icon"><AppIcon :name="meta(m.category).icon" :size="30" /></span>
        <span class="chip" :class="meta(m.category).color">{{ meta(m.category).label }}</span>
        <h3>{{ m.title }}</h3>
        <p class="preview-text">{{ m.content }}</p>
        <small class="muted">oleh {{ m.author_name }}</small>
      </article>
    </div>

    <div v-else class="empty card card-static">
      <span class="empty-emoji"><AppIcon name="mail" :size="34" /></span>
      <p>Belum ada pesan{{ activeCategory !== 'semua' ? ' di kategori ini' : '' }}. Tambahkan pesan pertamamu!</p>
    </div>

    <!-- Pembaca pesan -->
    <AppModal
      v-if="showReader && activeMessage"
      :title="meta(activeMessage.category).label"
      @close="showReader = false"
    >
      <div class="reader">
        <h3 class="reader-title script">{{ activeMessage.title }}</h3>
        <p class="reader-content">{{ activeMessage.content }}</p>
        <p class="reader-sign">
          — {{ activeMessage.author_name }}, {{ formatDateTime(activeMessage.created_at) }}
        </p>
      </div>

      <template #actions>
        <button class="btn btn-danger" @click="remove(activeMessage)">
          <AppIcon name="trash" :size="15" />
          Hapus
        </button>
        <button class="btn btn-soft" @click="openEdit(activeMessage)">
          <AppIcon name="edit" :size="15" />
          Ubah
        </button>
        <button class="btn btn-primary" @click="showReader = false">Tutup</button>
      </template>
    </AppModal>

    <!-- Form pesan -->
    <AppModal
      v-if="showModal"
      :title="editingId ? 'Ubah Pesan' : 'Tambah Pesan Open When'"
      @close="showModal = false"
    >
      <div v-if="error" class="alert alert-error">{{ error }}</div>

      <div class="field">
        <label>Kondisi</label>
        <select v-model="form.category" class="select">
          <option v-for="c in CATEGORIES" :key="c.value" :value="c.value">
            {{ c.label }}
          </option>
        </select>
      </div>

      <div class="field">
        <label>Judul Pesan</label>
        <input v-model="form.title" class="input" type="text" placeholder="Contoh: Peluk virtual untukmu" />
      </div>

      <div class="field">
        <label>Isi Pesan</label>
        <textarea v-model="form.content" class="textarea" placeholder="Tulis pesan yang ingin kamu sampaikan..." />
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
.filters {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  margin-bottom: 1.3rem;
}

.filter-chip {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  padding: 0.42rem 0.9rem;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.8);
  border: 1.5px solid var(--pink-200);
  font-size: 0.8rem;
  font-weight: 600;
  color: var(--text-mid);
  transition: all 0.22s ease;
}

.filter-chip:hover {
  border-color: var(--pink-300);
  color: var(--pink-500);
}

.filter-chip.active {
  background: linear-gradient(135deg, var(--pink-400), var(--purple-300));
  color: var(--white);
  border-color: transparent;
}

.envelope {
  cursor: pointer;
  display: flex;
  flex-direction: column;
  gap: 0.55rem;
  align-items: flex-start;
  background: linear-gradient(160deg, rgba(255, 255, 255, 0.95), rgba(240, 230, 255, 0.6));
}

.envelope-icon {
  display: inline-flex;
  color: var(--pink-400);
}

.envelope h3 {
  font-size: 1rem;
}

.preview-text {
  font-size: 0.83rem;
  color: var(--text-mid);
  line-height: 1.55;
  display: -webkit-box;
  -webkit-line-clamp: 3;
  line-clamp: 3;
  -webkit-box-orient: vertical;
  overflow: hidden;
  white-space: pre-wrap;
}

.reader-title {
  font-size: 1.7rem;
  color: var(--pink-500);
  margin-bottom: 0.8rem;
}

.reader-content {
  font-size: 0.95rem;
  line-height: 2;
  white-space: pre-wrap;
}

.reader-sign {
  text-align: right;
  font-size: 0.8rem;
  color: var(--text-soft);
  font-style: italic;
  margin-top: 1.4rem;
}

@media (max-width: 640px) {
  .reader-title {
    font-size: 1.4rem;
  }

  .reader-content {
    font-size: 0.92rem;
    line-height: 1.95;
  }

  .filter-chip {
    font-size: 0.76rem;
    padding: 0.38rem 0.75rem;
  }
}
</style>

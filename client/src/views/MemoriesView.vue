<script setup>
import { computed, onMounted, ref } from 'vue';
import { api } from '@/api/client';
import { formatDate, todayISO } from '@/utils/date';
import { fileToCompressedDataUrl } from '@/utils/image';
import { memoryPhotoUrl, bumpPhotoVersion } from '@/utils/media';
import { confirmDialog } from '@/stores/confirm';
import AppModal from '@/components/AppModal.vue';
import AppAvatar from '@/components/AppAvatar.vue';
import AppImage from '@/components/AppImage.vue';
import AppIcon from '@/components/AppIcon.vue';

/** KF-04 Our Memories: simpan, tampilkan, tambah, ubah, hapus kenangan. */
const memories = ref([]);
const loading = ref(true);
const saving = ref(false);
const error = ref('');
const search = ref('');

const showModal = ref(false);
const editingId = ref(null);
const form = ref({ title: '', memory_date: todayISO(), description: '', photo: '' });

const filtered = computed(() => {
  const q = search.value.trim().toLowerCase();
  if (!q) return memories.value;
  return memories.value.filter(
    (m) =>
      m.title.toLowerCase().includes(q) ||
      (m.description || '').toLowerCase().includes(q)
  );
});

async function load() {
  loading.value = true;
  try {
    memories.value = await api.get('/memories');
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}

function openCreate() {
  editingId.value = null;
  form.value = { title: '', memory_date: todayISO(), description: '', photo: '' };
  error.value = '';
  showModal.value = true;
}

function openEdit(memory) {
  editingId.value = memory.id;
  form.value = {
    title: memory.title,
    memory_date: memory.memory_date || '',
    description: memory.description || '',
    // Foto lama tidak ikut dikirim pada daftar; tampilkan lewat URL gambar server.
    photo: memory.has_photo ? memoryPhotoUrl(memory.id) : '',
  };
  error.value = '';
  showModal.value = true;
}

async function handlePhoto(event) {
  const file = event.target.files?.[0];
  if (!file) return;
  try {
    form.value.photo = await fileToCompressedDataUrl(file);
  } catch (e) {
    error.value = e.message;
  }
}

async function save() {
  error.value = '';
  if (!form.value.title.trim()) {
    error.value = 'Judul kenangan wajib diisi.';
    return;
  }

  saving.value = true;
  try {
    // Hanya kirim `photo` bila benar-benar gambar (data URL baru atau
    // dikosongkan untuk menghapus). URL pratinjau dari server tidak dikirim.
    const payload = {
      title: form.value.title,
      memory_date: form.value.memory_date,
      description: form.value.description,
    };
    if (!form.value.photo || form.value.photo.startsWith('data:')) {
      payload.photo = form.value.photo;
    }

    if (editingId.value) {
      await api.put(`/memories/${editingId.value}`, payload);
    } else {
      await api.post('/memories', payload);
    }
    bumpPhotoVersion();
    showModal.value = false;
    await load();
  } catch (e) {
    error.value = e.message;
  } finally {
    saving.value = false;
  }
}

async function remove(memory) {
  const ok = await confirmDialog({
    title: 'Hapus Kenangan?',
    message: `Kenangan "${memory.title}" akan dihapus selamanya.`,
  });
  if (!ok) return;
  try {
    await api.delete(`/memories/${memory.id}`);
    memories.value = memories.value.filter((m) => m.id !== memory.id);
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
        <h2 class="page-title">Our Memories</h2>
        <p class="page-subtitle">Kumpulan momen indah yang kita simpan bersama.</p>
      </div>
      <button class="btn btn-primary" @click="openCreate">Tambah Kenangan</button>
    </div>

    <div v-if="error && !showModal" class="alert alert-error">{{ error }}</div>

    <input v-model="search" class="input mb-2" type="search" placeholder="Cari kenangan..." />

    <div v-if="loading" class="empty">Memuat kenangan...</div>

    <div v-else-if="filtered.length" class="grid grid-2">
      <article v-for="m in filtered" :key="m.id" class="memory card">
        <div class="memory-photo">
          <AppImage v-if="m.has_photo" :src="memoryPhotoUrl(m.id)" :alt="m.title">
            <template #fallback>
              <AppIcon name="photo" :size="30" />
            </template>
          </AppImage>
          <div v-else class="placeholder" aria-hidden="true">
            <AppIcon name="photo" :size="46" />
          </div>
          <div class="memory-actions">
            <button class="btn-icon" title="Ubah" @click="openEdit(m)">
              <svg viewBox="0 0 24 24" width="15" height="15" aria-hidden="true">
                <path fill="currentColor" d="M3 17.25V21h3.75L17.81 9.94l-3.75-3.75L3 17.25zM20.71 7.04a1 1 0 000-1.41l-2.34-2.34a1 1 0 00-1.41 0l-1.83 1.83 3.75 3.75 1.83-1.83z" />
              </svg>
            </button>
            <button class="btn-icon danger" title="Hapus" @click="remove(m)">
              <svg viewBox="0 0 24 24" width="15" height="15" aria-hidden="true">
                <path fill="currentColor" d="M6 19a2 2 0 002 2h8a2 2 0 002-2V7H6v12zM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4z" />
              </svg>
            </button>
          </div>
        </div>

        <div class="memory-body">
          <h3>{{ m.title }}</h3>
          <p class="memory-date">{{ formatDate(m.memory_date) }}</p>
          <p v-if="m.description" class="memory-desc">{{ m.description }}</p>
          <div class="memory-author">
            <AppAvatar
              :name="m.author_name"
              :user-id="m.user_id"
              :has-avatar="m.author_has_avatar"
              size="sm"
            />
            <small>oleh {{ m.author_name }}</small>
          </div>
        </div>
      </article>
    </div>

    <div v-else class="empty card card-static">
      <p>Belum ada kenangan{{ search ? ' yang cocok' : '' }}. Yuk tambahkan momen pertamamu!</p>
    </div>

    <AppModal
      v-if="showModal"
      :title="editingId ? 'Ubah Kenangan' : 'Tambah Kenangan'"
      @close="showModal = false"
    >
      <div v-if="error" class="alert alert-error">{{ error }}</div>

      <div class="field">
        <label>Judul</label>
        <input v-model="form.title" class="input" type="text" placeholder="Contoh: Pertama kali ke pantai" />
      </div>

      <div class="field">
        <label>Tanggal</label>
        <input v-model="form.memory_date" class="input" type="date" />
      </div>

      <div class="field">
        <label>Deskripsi</label>
        <textarea v-model="form.description" class="textarea" placeholder="Ceritakan momen ini..." />
      </div>

      <div class="field">
        <label>Foto</label>
        <input class="input" type="file" accept="image/*" @change="handlePhoto" />
        <div v-if="form.photo" class="preview">
          <img :src="form.photo" alt="Pratinjau" />
          <button class="btn btn-danger btn-sm" @click="form.photo = ''">Hapus foto</button>
        </div>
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
.memory {
  padding: 0;
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

.memory-photo {
  position: relative;
  height: 210px;
  background: linear-gradient(135deg, var(--pink-100), var(--purple-100));
}

.memory-photo .placeholder {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--pink-300);
}

.memory-actions {
  position: absolute;
  top: 0.6rem;
  right: 0.6rem;
  display: flex;
  gap: 0.35rem;
  opacity: 0;
  transition: opacity 0.25s ease;
}

.memory:hover .memory-actions {
  opacity: 1;
}

/* Perangkat sentuh tidak punya hover: tombol harus selalu terlihat */
@media (hover: none) {
  .memory-actions {
    opacity: 1;
  }
}

.memory-actions .btn-icon {
  width: 34px;
  height: 34px;
  font-size: 0.85rem;
  background: rgba(255, 255, 255, 0.92);
}

.memory-actions .btn-icon.danger {
  color: #d9534f;
}

.memory-body {
  padding: 1rem 1.15rem 1.15rem;
  display: flex;
  flex-direction: column;
  flex: 1;
}

.memory-body h3 {
  font-size: 1.05rem;
  margin-bottom: 0.2rem;
}

.memory-date {
  font-size: 0.76rem;
  color: var(--pink-500);
  font-weight: 600;
  margin-bottom: 0.5rem;
}

.memory-desc {
  font-size: 0.85rem;
  color: var(--text-mid);
  line-height: 1.6;
  flex: 1;
  white-space: pre-wrap;
}

.memory-author {
  display: flex;
  align-items: center;
  gap: 0.45rem;
  margin-top: 0.8rem;
  padding-top: 0.7rem;
  border-top: 1.5px dashed var(--pink-100);
}

.memory-author small {
  font-size: 0.74rem;
  color: var(--text-soft);
}

.preview {
  margin-top: 0.6rem;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  align-items: flex-start;
}

.preview img {
  width: 100%;
  max-height: 200px;
  object-fit: cover;
  border-radius: var(--radius-sm);
}

@media (max-width: 640px) {
  .memory-photo {
    height: 180px;
  }

  .memory-body {
    padding: 0.9rem 1rem 1rem;
  }
}
</style>

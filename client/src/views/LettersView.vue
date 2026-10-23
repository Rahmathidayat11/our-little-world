<script setup>
import { computed, onMounted, ref } from 'vue';
import { api } from '@/api/client';
import { formatDateTime } from '@/utils/date';
import { confirmDialog } from '@/stores/confirm';
import AppModal from '@/components/AppModal.vue';
import AppAvatar from '@/components/AppAvatar.vue';
import AppIcon from '@/components/AppIcon.vue';

/** KF-05 Love Letters: buat, simpan, baca, ubah, hapus surat personal. */
const letters = ref([]);
const loading = ref(true);
const saving = ref(false);
const error = ref('');

const showModal = ref(false);
const showReader = ref(false);
const editingId = ref(null);
const activeLetter = ref(null);
const form = ref({ title: '', recipient: '', content: '' });

const sorted = computed(() =>
  [...letters.value].sort((a, b) => b.favorite - a.favorite)
);

async function load() {
  loading.value = true;
  try {
    letters.value = await api.get('/letters');
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}

function openCreate() {
  editingId.value = null;
  form.value = { title: '', recipient: '', content: '' };
  error.value = '';
  showModal.value = true;
}

function openEdit(letter) {
  editingId.value = letter.id;
  form.value = {
    title: letter.title,
    recipient: letter.recipient || '',
    content: letter.content,
  };
  error.value = '';
  showReader.value = false;
  showModal.value = true;
}

function openReader(letter) {
  activeLetter.value = letter;
  showReader.value = true;
}

async function save() {
  error.value = '';
  if (!form.value.title.trim() || !form.value.content.trim()) {
    error.value = 'Judul dan isi surat wajib diisi.';
    return;
  }

  saving.value = true;
  try {
    if (editingId.value) {
      await api.put(`/letters/${editingId.value}`, form.value);
    } else {
      await api.post('/letters', form.value);
    }
    showModal.value = false;
    await load();
  } catch (e) {
    error.value = e.message;
  } finally {
    saving.value = false;
  }
}

async function toggleFavorite(letter) {
  try {
    const updated = await api.put(`/letters/${letter.id}`, { favorite: letter.favorite ? 0 : 1 });
    const index = letters.value.findIndex((l) => l.id === letter.id);
    if (index !== -1) letters.value[index] = updated;
  } catch (e) {
    error.value = e.message;
  }
}

async function remove(letter) {
  const ok = await confirmDialog({
    title: 'Hapus Surat?',
    message: `Surat "${letter.title}" akan dihapus selamanya.`,
  });
  if (!ok) return;
  try {
    await api.delete(`/letters/${letter.id}`);
    letters.value = letters.value.filter((l) => l.id !== letter.id);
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
        <h2 class="page-title">Love Letters</h2>
        <p class="page-subtitle">Surat-surat kecil yang kita tulis dari hati ke hati.</p>
      </div>
      <button class="btn btn-primary" @click="openCreate">Tulis Surat</button>
    </div>

    <div v-if="error && !showModal" class="alert alert-error">{{ error }}</div>

    <div v-if="loading" class="empty">Memuat surat...</div>

    <div v-else-if="sorted.length" class="grid grid-2">
      <article
        v-for="l in sorted"
        :key="l.id"
        class="letter card"
        :class="{ favorite: l.favorite }"
        @click="openReader(l)"
      >
        <div class="letter-head">
          <span class="stamp" aria-hidden="true">
            <svg viewBox="0 0 24 24" width="20" height="20">
              <path
                fill="currentColor"
                d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"
              />
            </svg>
          </span>
          <button
            class="fav"
            :class="{ active: l.favorite }"
            :title="l.favorite ? 'Hapus dari favorit' : 'Tandai favorit'"
            @click.stop="toggleFavorite(l)"
          >
            <AppIcon name="star" :size="16" />
          </button>
        </div>

        <h3>{{ l.title }}</h3>
        <p v-if="l.recipient" class="recipient">Untuk: {{ l.recipient }}</p>
        <p class="excerpt">{{ l.content }}</p>

        <div class="letter-foot">
          <div class="row">
            <AppAvatar
              :name="l.author_name"
              :user-id="l.user_id"
              :has-avatar="l.author_has_avatar"
              size="sm"
            />
            <small>{{ l.author_name }}</small>
          </div>
          <small class="muted">{{ formatDateTime(l.updated_at) }}</small>
        </div>
      </article>
    </div>

    <div v-else class="empty card card-static">
      <p>Belum ada surat. Tulis surat pertamamu untuk pasangan!</p>
    </div>

    <!-- Pembaca surat -->
    <AppModal v-if="showReader && activeLetter" title="Surat Cinta" @close="showReader = false">
      <div class="reader">
        <h3 class="reader-title script">{{ activeLetter.title }}</h3>
        <p v-if="activeLetter.recipient" class="reader-recipient">Untuk: {{ activeLetter.recipient }}</p>
        <p class="reader-content">{{ activeLetter.content }}</p>
        <p class="reader-sign">
          — {{ activeLetter.author_name }}, {{ formatDateTime(activeLetter.updated_at) }}
        </p>
      </div>

      <template #actions>
        <button class="btn btn-danger" @click="remove(activeLetter)">Hapus</button>
        <button class="btn btn-soft" @click="openEdit(activeLetter)">Ubah</button>
        <button class="btn btn-primary" @click="showReader = false">Tutup</button>
      </template>
    </AppModal>

    <!-- Form surat -->
    <AppModal
      v-if="showModal"
      :title="editingId ? 'Ubah Surat' : 'Tulis Surat Baru'"
      @close="showModal = false"
    >
      <div v-if="error" class="alert alert-error">{{ error }}</div>

      <div class="field">
        <label>Judul Surat</label>
        <input v-model="form.title" class="input" type="text" placeholder="Contoh: Untuk kamu yang selalu kucintai" />
      </div>

      <div class="field">
        <label>Untuk</label>
        <input v-model="form.recipient" class="input" type="text" placeholder="Nama pasangan" />
      </div>

      <div class="field">
        <label>Isi Surat</label>
        <textarea
          v-model="form.content"
          class="textarea letter-input"
          placeholder="Tuliskan perasaanmu di sini..."
        />
      </div>

      <template #actions>
        <button class="btn btn-ghost" @click="showModal = false">Batal</button>
        <button class="btn btn-primary" :disabled="saving" @click="save">
          {{ saving ? 'Menyimpan...' : 'Simpan Surat' }}
        </button>
      </template>
    </AppModal>
  </div>
</template>

<style scoped>
.letter {
  cursor: pointer;
  display: flex;
  flex-direction: column;
  background: linear-gradient(160deg, rgba(255, 255, 255, 0.95), rgba(255, 245, 248, 0.9));
  border: 1px solid var(--pink-100);
}

.letter.favorite {
  border-color: var(--pink-300);
  box-shadow: var(--shadow-md);
}

.letter-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 0.5rem;
}

.stamp {
  display: inline-flex;
  color: var(--pink-400);
}

.fav {
  display: inline-flex;
  color: var(--pink-200);
  transition: transform 0.2s, color 0.2s;
}

.fav:hover { transform: scale(1.2); }
.fav.active { color: #ffb703; }

.letter h3 {
  font-size: 1.08rem;
  margin-bottom: 0.25rem;
}

.recipient {
  font-size: 0.78rem;
  color: var(--purple-300);
  font-weight: 600;
  margin-bottom: 0.5rem;
}

.excerpt {
  font-size: 0.85rem;
  color: var(--text-mid);
  line-height: 1.6;
  flex: 1;
  display: -webkit-box;
  -webkit-line-clamp: 3;
  line-clamp: 3;
  -webkit-box-orient: vertical;
  overflow: hidden;
  white-space: pre-wrap;
}

.letter-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-top: 0.9rem;
  padding-top: 0.7rem;
  border-top: 1.5px dashed var(--pink-100);
}

.letter-foot small {
  font-size: 0.74rem;
  color: var(--text-soft);
}

.reader {
  background: repeating-linear-gradient(
    180deg,
    transparent,
    transparent 30px,
    rgba(255, 200, 220, 0.25) 31px
  );
  padding: 0.4rem 0.2rem;
}

.reader-title {
  font-size: 1.8rem;
  color: var(--pink-500);
  margin-bottom: 0.2rem;
}

.reader-recipient {
  font-size: 0.82rem;
  color: var(--purple-300);
  font-weight: 600;
  margin-bottom: 1rem;
}

.reader-content {
  font-size: 0.95rem;
  line-height: 2.1;
  color: var(--text-dark);
  white-space: pre-wrap;
}

.reader-sign {
  text-align: right;
  font-size: 0.8rem;
  color: var(--text-soft);
  font-style: italic;
  margin-top: 1.4rem;
}

.letter-input {
  min-height: 200px;
  line-height: 2;
}

@media (max-width: 640px) {
  .reader-title {
    font-size: 1.45rem;
  }

  .reader-content {
    font-size: 0.92rem;
    line-height: 1.95;
  }

  /* Avatar + nama + tanggal menumpuk agar tidak berdesakan */
  .letter-foot {
    flex-direction: column;
    align-items: flex-start;
    gap: 0.5rem;
  }

  .letter-input {
    min-height: 160px;
  }
}
</style>

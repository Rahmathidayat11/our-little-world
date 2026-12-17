<script setup>
import { computed, onMounted, ref } from 'vue';
import { api } from '@/api/client';
import { formatDate, relativeLabel, todayISO } from '@/utils/date';
import { confirmDialog } from '@/stores/confirm';
import AppModal from '@/components/AppModal.vue';
import AppIcon from '@/components/AppIcon.vue';

/** KF-10 Special Surprise: halaman kejutan berdasarkan tanggal yang ditentukan. */
const surprises = ref([]);
const loading = ref(true);
const saving = ref(false);
const error = ref('');

const showModal = ref(false);
const showReveal = ref(false);
const editingId = ref(null);
const lockedEdit = ref(false);
const activeSurprise = ref(null);
const form = ref({ title: '', content: '', reveal_date: todayISO() });

const revealed = computed(() => surprises.value.filter((s) => s.revealed));
const locked = computed(() => surprises.value.filter((s) => !s.revealed));

async function load() {
  loading.value = true;
  try {
    surprises.value = await api.get('/surprises');
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}

function openCreate() {
  editingId.value = null;
  lockedEdit.value = false;
  form.value = { title: '', content: '', reveal_date: todayISO() };
  error.value = '';
  showModal.value = true;
}

function openEdit(item) {
  editingId.value = item.id;
  // Kejutan terkunci: server menyembunyikan `content` (null), jadi hanya
  // judul & tanggal yang boleh diubah tanpa menimpa isi aslinya.
  lockedEdit.value = !item.revealed;
  form.value = {
    title: item.title,
    content: item.content || '',
    reveal_date: item.reveal_date,
  };
  error.value = '';
  showModal.value = true;
}

function openReveal(item) {
  if (!item.revealed) return;
  activeSurprise.value = item;
  showReveal.value = true;
}

async function save() {
  error.value = '';
  if (!form.value.title.trim() || !form.value.reveal_date) {
    error.value = 'Judul dan tanggal muncul wajib diisi.';
    return;
  }
  if (!lockedEdit.value && !form.value.content.trim()) {
    error.value = 'Isi kejutan wajib diisi.';
    return;
  }

  const payload = { title: form.value.title, reveal_date: form.value.reveal_date };
  if (!lockedEdit.value) payload.content = form.value.content;

  saving.value = true;
  try {
    if (editingId.value) {
      await api.put(`/surprises/${editingId.value}`, payload);
    } else {
      await api.post('/surprises', payload);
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
    title: 'Hapus Kejutan?',
    message: `Kejutan "${item.title}" akan dihapus selamanya.`,
  });
  if (!ok) return;
  try {
    await api.delete(`/surprises/${item.id}`);
    surprises.value = surprises.value.filter((s) => s.id !== item.id);
    showReveal.value = false;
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
        <h2 class="page-title">Special Surprise</h2>
        <p class="page-subtitle">Kejutan kecil yang akan terbuka sendiri pada tanggal istimewa.</p>
      </div>
      <button class="btn btn-primary" @click="openCreate">
        <AppIcon name="gift" :size="16" />
        Buat Kejutan
      </button>
    </div>

    <div v-if="error && !showModal" class="alert alert-error">{{ error }}</div>

    <div v-if="loading" class="empty">Memuat kejutan...</div>

    <template v-else>
      <!-- Kejutan yang sudah terbuka -->
      <section v-if="revealed.length" class="mb-2">
        <h3 class="block-title">Sudah Terbuka ({{ revealed.length }})</h3>
        <div class="grid grid-2">
          <article
            v-for="s in revealed"
            :key="s.id"
            class="surprise-card opened card"
            @click="openReveal(s)"
          >
            <span class="surprise-icon heartbeat"><AppIcon name="party" :size="30" /></span>
            <h3>{{ s.title }}</h3>
            <p class="surprise-content">{{ s.content }}</p>
            <div class="surprise-foot">
              <span class="chip chip-mint">
                <AppIcon name="check" :size="13" />
                Terbuka {{ formatDate(s.reveal_date) }}
              </span>
              <div class="row">
                <button class="btn-icon" title="Ubah" @click.stop="openEdit(s)">
                  <AppIcon name="edit" :size="15" />
                </button>
                <button class="btn-icon danger" title="Hapus" @click.stop="remove(s)">
                  <AppIcon name="trash" :size="15" />
                </button>
              </div>
            </div>
          </article>
        </div>
      </section>

      <!-- Kejutan terkunci -->
      <section v-if="locked.length">
        <h3 class="block-title">Masih Terkunci ({{ locked.length }})</h3>
        <div class="grid grid-3">
          <article v-for="s in locked" :key="s.id" class="surprise-card locked card">
            <span class="lock-icon"><AppIcon name="lock" :size="30" /></span>
            <h3>{{ s.title }}</h3>
            <p class="locked-text">Isi kejutan masih tersembunyi...</p>
            <div class="surprise-foot column">
              <span class="chip chip-peach">
                <AppIcon name="calendar" :size="13" />
                {{ formatDate(s.reveal_date) }}
              </span>
              <span class="days-left">{{ relativeLabel(s.reveal_date) }}</span>
              <div class="row">
                <button class="btn-icon" title="Ubah" @click="openEdit(s)">
                  <AppIcon name="edit" :size="15" />
                </button>
                <button class="btn-icon danger" title="Hapus" @click="remove(s)">
                  <AppIcon name="trash" :size="15" />
                </button>
              </div>
            </div>
          </article>
        </div>
      </section>

      <div v-if="!surprises.length" class="empty card card-static">
        <span class="empty-emoji"><AppIcon name="gift" :size="34" /></span>
        <p>Belum ada kejutan. Siapkan sesuatu yang manis untuk pasangan!</p>
      </div>
    </template>

    <!-- Pembaca kejutan -->
    <AppModal
      v-if="showReveal && activeSurprise"
      title="Kejutan Spesial"
      @close="showReveal = false"
    >
      <div class="reveal">
        <h3 class="reveal-title script">{{ activeSurprise.title }}</h3>
        <p class="reveal-content">{{ activeSurprise.content }}</p>
        <p class="reveal-sign">— {{ activeSurprise.author_name }}</p>
      </div>

      <template #actions>
        <button class="btn btn-primary" @click="showReveal = false">Tutup</button>
      </template>
    </AppModal>

    <!-- Form kejutan -->
    <AppModal
      v-if="showModal"
      :title="editingId ? 'Ubah Kejutan' : 'Buat Kejutan Baru'"
      @close="showModal = false"
    >
      <div v-if="error" class="alert alert-error">{{ error }}</div>

      <div class="field">
        <label>Judul Kejutan</label>
        <input v-model="form.title" class="input" type="text" placeholder="Contoh: Kejutan ulang tahun" />
      </div>

      <div class="field">
        <label>Tanggal Muncul</label>
        <input v-model="form.reveal_date" class="input" type="date" />
      </div>

      <div class="field">
        <label>Isi Kejutan</label>
        <textarea
          v-if="!lockedEdit"
          v-model="form.content"
          class="textarea"
          placeholder="Tulis pesan atau kejutanmu di sini..."
        />
        <p v-else class="muted">
          Isi kejutan masih tersembunyi sampai tanggalnya tiba, jadi belum bisa diubah sekarang.
          Kamu tetap bisa mengubah judul dan tanggal muncul.
        </p>
      </div>

      <p v-if="!lockedEdit" class="muted mt-1">
        Isi kejutan tidak akan terlihat sebelum tanggal yang ditentukan.
      </p>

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
.block-title {
  font-size: 1rem;
  margin-bottom: 0.8rem;
}

.mb-2 {
  margin-bottom: 1.6rem;
}

.surprise-card {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  padding: 1.2rem;
}

.surprise-card.opened {
  cursor: pointer;
  background: linear-gradient(160deg, rgba(255, 255, 255, 0.95), rgba(216, 245, 236, 0.55));
  border-color: rgba(216, 245, 236, 0.9);
}

.surprise-card.locked {
  background: linear-gradient(160deg, rgba(255, 255, 255, 0.85), rgba(240, 230, 255, 0.6));
  text-align: center;
  align-items: center;
}

.surprise-icon {
  display: inline-flex;
  color: var(--pink-400);
}

.lock-icon {
  display: inline-flex;
  color: var(--purple-300);
  opacity: 0.85;
}

.surprise-card h3 {
  font-size: 1.02rem;
}

.surprise-content {
  font-size: 0.85rem;
  line-height: 1.6;
  color: var(--text-mid);
  display: -webkit-box;
  -webkit-line-clamp: 3;
  line-clamp: 3;
  -webkit-box-orient: vertical;
  overflow: hidden;
  white-space: pre-wrap;
}

.locked-text {
  font-size: 0.82rem;
  color: var(--text-soft);
  font-style: italic;
}

.surprise-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  margin-top: 0.7rem;
  padding-top: 0.7rem;
  border-top: 1.5px dashed var(--pink-100);
  width: 100%;
  flex-wrap: wrap;
}

.surprise-foot.column {
  flex-direction: column;
  align-items: center;
}

.days-left {
  font-size: 0.78rem;
  font-weight: 700;
  color: var(--pink-500);
}

.btn-icon.danger {
  color: #d9534f;
}

.reveal-title {
  font-size: 1.8rem;
  color: var(--pink-500);
  margin-bottom: 0.8rem;
}

.reveal-content {
  font-size: 0.95rem;
  line-height: 2;
  white-space: pre-wrap;
}

.reveal-sign {
  text-align: right;
  font-size: 0.82rem;
  color: var(--text-soft);
  font-style: italic;
  margin-top: 1.2rem;
}

@media (max-width: 640px) {
  .reveal-title {
    font-size: 1.45rem;
  }

  .reveal-content {
    font-size: 0.92rem;
    line-height: 1.95;
  }
}
</style>

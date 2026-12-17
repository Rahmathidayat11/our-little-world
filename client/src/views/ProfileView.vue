<script setup>
import { computed, onMounted, ref } from 'vue';
import { useRouter } from 'vue-router';
import { api } from '@/api/client';
import { useAuthStore } from '@/stores/auth';
import { formatDate } from '@/utils/date';
import { fileToCompressedDataUrl } from '@/utils/image';
import { userAvatarUrl, bumpAvatarVersion } from '@/utils/media';
import AppAvatar from '@/components/AppAvatar.vue';
import AppIcon from '@/components/AppIcon.vue';
import { useSeasonStore } from '@/stores/season';
import { SEASONS } from '@/utils/season';

/** KF-12 Profile Settings: atur nama tampilan, foto profil, dan info personal. */
const auth = useAuthStore();
const router = useRouter();
const { season } = useSeasonStore();

/** Pengikat radio mode musim ke store (dua arah). */
const seasonMode = computed({
  get: () => season.mode,
  set: (value) => season.setMode(value),
});

const form = ref({ display_name: '', avatar: '', bio: '' });
const partners = ref([]);
const couple = ref(null);
const copied = ref(false);
const loading = ref(true);
const saving = ref(false);
const error = ref('');
const success = ref('');
const joinCode = ref('');
const joining = ref(false);

async function load() {
  loading.value = true;
  try {
    const [me, users, coupleInfo] = await Promise.all([
      api.get('/profile'),
      api.get('/profile/users'),
      api.get('/profile/couple'),
    ]);
    // Avatar base64 tidak lagi dikirim server; pratinjau memakai URL gambar terpisah.
    form.value = {
      display_name: me.display_name,
      avatar: me.has_avatar ? userAvatarUrl(me.id) : '',
      bio: me.bio || '',
    };
    partners.value = users.filter((u) => u.id !== me.id);
    couple.value = coupleInfo;
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}

/** Salin kode pasangan ke papan klip. */
async function copyCode() {
  if (!couple.value?.code) return;
  try {
    await navigator.clipboard.writeText(couple.value.code);
    copied.value = true;
    setTimeout(() => (copied.value = false), 2000);
  } catch {
    error.value = 'Gagal menyalin. Salin kode secara manual.';
  }
}

/** Bagikan kode pasangan lewat WhatsApp. */
function shareViaWhatsApp() {
  if (!couple.value?.code) return;
  const text = `Ayo masuk ke dunia kecil kita. Daftar di website ini lalu masukkan kode pasangan: ${couple.value.code}`;
  window.open(`https://wa.me/?text=${encodeURIComponent(text)}`, '_blank');
}

/** Hubungkan akun ini ke pasangan lewat kode pasangan. */
async function joinCouple() {
  const code = joinCode.value.trim();
  if (!code || joining.value) return;
  error.value = '';
  joining.value = true;
  try {
    await api.post('/profile/couple/join', { code });
    joinCode.value = '';
    await load();
    success.value = 'Berhasil terhubung dengan pasangan';
    setTimeout(() => (success.value = ''), 2500);
  } catch (e) {
    error.value = e.message;
  } finally {
    joining.value = false;
  }
}

async function handleAvatar(event) {
  const file = event.target.files?.[0];
  if (!file) return;
  try {
    form.value.avatar = await fileToCompressedDataUrl(file, 400, 0.85);
  } catch (e) {
    error.value = e.message;
  }
}

async function save() {
  error.value = '';
  success.value = '';
  saving.value = true;

  try {
    // Hanya kirim `avatar` bila benar-benar gambar baru (data URL).
    // Bila tidak diubah, nilai `form.avatar` hanyalah URL pratinjau dari server.
    const payload = { display_name: form.display_name, bio: form.bio };
    if (!form.avatar || form.avatar.startsWith('data:')) {
      payload.avatar = form.avatar;
    }

    const updated = await api.put('/profile', payload);
    // Avatar di-cache lama oleh browser; naikkan versi agar foto baru langsung tampil.
    if (payload.avatar !== undefined) bumpAvatarVersion();
    auth.updateUser(updated);
    form.value.avatar = updated.has_avatar ? userAvatarUrl(updated.id) : '';
    success.value = 'Profil berhasil diperbarui';
    setTimeout(() => (success.value = ''), 2500);
  } catch (e) {
    error.value = e.message;
  } finally {
    saving.value = false;
  }
}

/** KF-14 Logout */
async function handleLogout() {
  await auth.logout();
  router.push({ name: 'login' });
}

onMounted(load);
</script>

<template>
  <div>
    <div class="page-header">
      <div>
        <h2 class="page-title">Profile Settings</h2>
        <p class="page-subtitle">Atur bagaimana kamu tampil di dunia kecil kita.</p>
      </div>
    </div>

    <div v-if="error" class="alert alert-error">{{ error }}</div>
    <div v-if="success" class="alert alert-success">{{ success }}</div>

    <div v-if="loading" class="empty">Memuat profil...</div>

    <template v-else>
      <div class="profile-grid">
        <div class="card card-static">
          <h3 class="block-title">Profil Saya</h3>

          <div class="avatar-section">
            <AppAvatar :name="form.display_name" :src="form.avatar" size="lg" />
            <div>
              <label class="btn btn-soft btn-sm file-btn">
                <AppIcon name="camera" :size="16" />
                Ganti Foto
                <input type="file" accept="image/*" @change="handleAvatar" hidden />
              </label>
              <button
                v-if="form.avatar"
                class="btn btn-ghost btn-sm mt-1"
                @click="form.avatar = ''"
              >
                Hapus Foto
              </button>
            </div>
          </div>

          <div class="field">
            <label>Nama Tampilan</label>
            <input v-model="form.display_name" class="input" type="text" placeholder="Nama kamu" />
          </div>

          <div class="field">
            <label>Username</label>
            <input class="input" type="text" :value="auth.user?.username" disabled />
            <small class="muted">Username tidak dapat diubah.</small>
          </div>

          <div class="field">
            <label>Tentang Saya</label>
            <textarea
              v-model="form.bio"
              class="textarea"
              placeholder="Ceritakan sedikit tentang dirimu..."
            />
          </div>

          <button class="btn btn-primary full" :disabled="saving" @click="save">
            <AppIcon name="save" :size="16" />
            {{ saving ? 'Menyimpan...' : 'Simpan Perubahan' }}
          </button>
        </div>

        <div class="side-col">
          <div class="card card-static">
            <h3 class="block-title">Pasangan</h3>

            <div v-if="couple" class="couple-code">
              <p class="muted">
                Bagikan kode ini kepada pasanganmu. Ia bisa memakainya saat mendaftar, atau
                memasukkannya di kolom kode pasangan di halaman Profil miliknya.
              </p>
              <div class="code-row">
                <code class="code-value">{{ couple.code }}</code>
                <button class="btn btn-soft btn-sm" @click="copyCode">
                  <AppIcon name="copy" :size="15" />
                  {{ copied ? 'Tersalin' : 'Salin' }}
                </button>
              </div>
              <button class="btn btn-ghost btn-sm mt-1" @click="shareViaWhatsApp">
                <AppIcon name="share" :size="15" />
                Kirim lewat WhatsApp
              </button>

              <p v-if="couple.connected" class="status-ok">
                Kalian sudah terhubung.
              </p>
              <p v-else class="muted">
                Menunggu pasangan bergabung ({{ couple.member_count }} dari {{ couple.max_members }}).
              </p>
            </div>

            <form v-if="couple && !couple.connected" class="join-box" @submit.prevent="joinCouple">
              <label for="joinCode">Punya kode dari pasanganmu?</label>
              <div class="join-row">
                <input
                  id="joinCode"
                  v-model="joinCode"
                  class="input"
                  type="text"
                  placeholder="LOVE-XXXXXX"
                  autocomplete="off"
                />
                <button class="btn btn-primary btn-sm" type="submit" :disabled="joining">
                  {{ joining ? 'Menghubungkan...' : 'Hubungkan' }}
                </button>
              </div>
              <small class="muted">
                Masukkan kode pasangan setelah daftar. Kamu dan pasanganmu akan berbagi satu dunia
                yang sama.
              </small>
            </form>

            <div v-if="partners.length" class="partner-list">
              <div v-for="p in partners" :key="p.id" class="partner">
                <AppAvatar
                  :name="p.display_name"
                  :user-id="p.id"
                  :has-avatar="p.has_avatar"
                />
                <div>
                  <strong>{{ p.display_name }}</strong>
                  <small>@{{ p.username }}</small>
                  <p v-if="p.bio" class="partner-bio">{{ p.bio }}</p>
                </div>
              </div>
            </div>
            <div v-else class="empty">
              <span class="empty-emoji"><AppIcon name="heart" :size="34" /></span>
              <p>Pasanganmu belum mendaftar.</p>
            </div>
          </div>

          <div class="card card-static">
            <h3 class="block-title">Tema Musiman</h3>
            <p class="muted">
              Tema mengikuti musim di dunia nyata. Saat ini:
              <strong>{{ season.meta.label }}</strong> ({{ season.meta.months }}).
            </p>

            <label class="season-row">
              <input type="radio" name="season-mode" value="auto" v-model="seasonMode" />
              <span>Otomatis mengikuti musim</span>
            </label>
            <label class="season-row">
              <input type="radio" name="season-mode" value="manual" v-model="seasonMode" />
              <span>Pilih sendiri</span>
            </label>

            <div class="season-grid" :class="{ disabled: season.mode === 'auto' }">
              <button
                v-for="s in SEASONS"
                :key="s.value"
                class="season-btn"
                :class="{ active: season.activeSeason === s.value }"
                :disabled="season.mode === 'auto'"
                @click="season.setSeason(s.value)"
              >
                <AppIcon :name="s.icon" :size="16" />
                <span>{{ s.label }}</span>
              </button>
            </div>
          </div>

          <div class="card card-static">
            <h3 class="block-title">Akun</h3>
            <p class="muted">Terdaftar sejak {{ formatDate(auth.user?.created_at) }}</p>
            <button class="btn btn-danger full mt-2" @click="handleLogout">
              <AppIcon name="logout" :size="16" />
              Logout dari Akun
            </button>
          </div>
        </div>
      </div>
    </template>
  </div>
</template>

<style scoped>
.profile-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
  gap: 1.2rem;
  align-items: start;
}

.side-col {
  display: flex;
  flex-direction: column;
  gap: 1.2rem;
}

.block-title {
  font-size: 1rem;
  margin-bottom: 1rem;
}

.avatar-section {
  display: flex;
  align-items: center;
  gap: 1.1rem;
  margin-bottom: 1.4rem;
  padding-bottom: 1.2rem;
  border-bottom: 1.5px dashed var(--pink-100);
}

.file-btn {
  cursor: pointer;
}

.full {
  width: 100%;
}

.season-row {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  font-size: 0.88rem;
  margin-top: 0.5rem;
  cursor: pointer;
}

.season-row input {
  accent-color: var(--pink-400);
}

.season-grid {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 0.5rem;
  margin-top: 0.9rem;
  transition: opacity 0.25s ease;
}

.season-grid.disabled {
  opacity: 0.45;
}

.season-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.4rem;
  padding: 0.55rem 0.7rem;
  border-radius: var(--radius-sm);
  border: 1.5px solid var(--pink-100);
  background: var(--white);
  color: var(--text-mid);
  font-size: 0.84rem;
  font-weight: 600;
  transition: all 0.2s ease;
}

.season-btn:hover:not(:disabled) {
  border-color: var(--pink-300);
  color: var(--text-dark);
}

.season-btn.active {
  border-color: var(--pink-400);
  background: linear-gradient(135deg, var(--pink-100), var(--lavender));
  color: var(--text-dark);
}

.season-btn:disabled {
  cursor: default;
}

.partner-list {
  display: flex;
  flex-direction: column;
  gap: 0.9rem;
}

.couple-code {
  margin-bottom: 1rem;
  padding-bottom: 1rem;
  border-bottom: 1.5px dashed var(--pink-100);
}

.join-box {
  margin-bottom: 1rem;
  padding-bottom: 1rem;
  border-bottom: 1.5px dashed var(--pink-100);
}

.join-box label {
  display: block;
  font-size: 0.82rem;
  font-weight: 600;
  color: var(--text-mid);
  margin-bottom: 0.45rem;
}

.join-row {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 0.45rem;
}

.join-row .input {
  flex: 1;
  text-transform: uppercase;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  letter-spacing: 0.06em;
}

.code-row {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  margin-top: 0.7rem;
}

.code-value {
  flex: 1;
  padding: 0.55rem 0.8rem;
  background: var(--pink-50);
  border: 1.5px dashed var(--pink-200);
  border-radius: var(--radius-sm);
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 1rem;
  font-weight: 700;
  letter-spacing: 0.08em;
  color: var(--text-dark);
  text-align: center;
}

.status-ok {
  font-size: 0.82rem;
  font-weight: 600;
  color: var(--pink-500);
  margin-top: 0.6rem;
}

.partner {
  display: flex;
  gap: 0.8rem;
  align-items: flex-start;
  padding: 0.7rem;
  background: var(--pink-50);
  border-radius: var(--radius-sm);
}

.partner strong {
  display: block;
  font-size: 0.9rem;
}

.partner small {
  font-size: 0.73rem;
  color: var(--text-soft);
}

.partner-bio {
  font-size: 0.8rem;
  color: var(--text-mid);
  margin-top: 0.3rem;
  line-height: 1.5;
}

@media (max-width: 640px) {
  .profile-grid {
    grid-template-columns: 1fr;
    gap: 1rem;
  }

  /* Baris kode pasangan menumpuk agar tombol Salin/WA tidak terpotong */
  .code-row {
    flex-direction: column;
    align-items: stretch;
    gap: 0.5rem;
  }

  .code-row .btn {
    width: 100%;
  }

  .code-value {
    font-size: 0.95rem;
    letter-spacing: 0.06em;
  }
}

@media (max-width: 380px) {
  .season-grid {
    gap: 0.4rem;
  }

  .season-btn {
    font-size: 0.8rem;
    padding: 0.5rem 0.5rem;
  }
}
</style>

<script setup>
import { ref } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { useAuthStore } from '@/stores/auth';
import FloatingHearts from '@/components/FloatingHearts.vue';

const auth = useAuthStore();
const router = useRouter();
const route = useRoute();

const mode = ref('login'); // login | register
const username = ref('');
const password = ref('');
const displayName = ref('');
const inviteCode = ref('');
const error = ref('');
const loading = ref(false);

/** Kode pasangan yang dibuat otomatis untuk akun baru (tanpa kode pasangan). */
const createdCode = ref('');
const copied = ref(false);

function gotoApp() {
  const redirect = route.query.redirect;
  router.push(typeof redirect === 'string' ? redirect : { name: 'dashboard' });
}

async function submit() {
  error.value = '';
  loading.value = true;

  try {
    if (mode.value === 'login') {
      await auth.login(username.value, password.value);
      gotoApp();
    } else {
      const data = await auth.register(
        username.value,
        password.value,
        displayName.value,
        inviteCode.value
      );
      // Akun baru tanpa kode → tampilkan kode pasangan yang dibuat server.
      if (data.couple_code && !data.joined_existing) {
        createdCode.value = data.couple_code;
      } else {
        gotoApp();
      }
    }
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}

async function copyCreatedCode() {
  try {
    await navigator.clipboard.writeText(createdCode.value);
    copied.value = true;
    setTimeout(() => (copied.value = false), 2000);
  } catch {
    error.value = 'Gagal menyalin kode. Salin secara manual.';
  }
}

function switchMode() {
  mode.value = mode.value === 'login' ? 'register' : 'login';
  error.value = '';
}
</script>

<template>
  <div class="auth-page">
    <FloatingHearts />

    <div class="auth-card">
      <div class="auth-head">
        <h1 class="script">Our Little World</h1>
        <p>Rumah kecil tempat kita menyimpan semua kenangan</p>
      </div>

      <div class="tabs">
        <button :class="{ active: mode === 'login' }" @click="mode = 'login'">Masuk</button>
        <button :class="{ active: mode === 'register' }" @click="mode = 'register'">Daftar</button>
      </div>

      <div v-if="createdCode" class="created-box">
        <h2 class="created-title">Akunmu siap!</h2>
        <p class="muted">
          Ini kode pasanganmu. Bagikan ke pasanganmu supaya ia bisa bergabung — atau masukkan
          kode pasanganmu nanti di halaman Profil.
        </p>
        <div class="code-row">
          <code class="code-value">{{ createdCode }}</code>
          <button class="btn btn-soft btn-sm" @click="copyCreatedCode">
            {{ copied ? 'Tersalin' : 'Salin' }}
          </button>
        </div>
        <button class="btn btn-primary full" @click="gotoApp">Masuk ke dunia kita</button>
      </div>

      <form v-else @submit.prevent="submit">
        <div v-if="error" class="alert alert-error">{{ error }}</div>

        <div v-if="mode === 'register'" class="field">
          <label for="displayName">Nama Tampilan</label>
          <input
            id="displayName"
            v-model="displayName"
            class="input"
            type="text"
            placeholder="Nama yang akan tampil di website"
          />
        </div>

        <div class="field">
          <label for="username">Username</label>
          <input
            id="username"
            v-model="username"
            class="input"
            type="text"
            placeholder="Username unik kamu"
            autocomplete="username"
            required
          />
          <small v-if="mode === 'register'" class="muted">
            Username harus unik — tidak boleh sama dengan pengguna lain.
          </small>
        </div>

        <div class="field">
          <label for="password">Password</label>
          <input
            id="password"
            v-model="password"
            class="input"
            type="password"
            :placeholder="mode === 'login' ? 'Password kamu' : 'Minimal 8 karakter'"
            :autocomplete="mode === 'login' ? 'current-password' : 'new-password'"
            required
          />
        </div>

        <div v-if="mode === 'register'" class="field">
          <label for="inviteCode">Kode Pasangan (opsional)</label>
          <input
            id="inviteCode"
            v-model="inviteCode"
            class="input"
            type="text"
            placeholder="Contoh: LOVE-7K2Q4M"
            autocomplete="off"
          />
          <small class="muted">
            Belum punya pasangan? Biarkan kosong — kamu tetap bisa daftar dan akan mendapat kode
            pasangan sendiri. Kode milik pasanganmu bisa dimasukkan nanti di halaman Profil.
          </small>
        </div>

        <button class="btn btn-primary full" type="submit" :disabled="loading">
          {{ loading ? 'Memproses...' : mode === 'login' ? 'Masuk' : 'Buat Akun' }}
        </button>
      </form>

      <p v-if="!createdCode" class="switch">
        {{ mode === 'login' ? 'Belum punya akun?' : 'Sudah punya akun?' }}
        <button @click="switchMode">
          {{ mode === 'login' ? 'Daftar sekarang' : 'Masuk di sini' }}
        </button>
      </p>
    </div>
  </div>
</template>

<style scoped>
.auth-page {
  min-height: 100vh;
  min-height: 100dvh;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1.5rem;
  padding-top: calc(1.5rem + env(safe-area-inset-top, 0px));
  padding-bottom: calc(1.5rem + env(safe-area-inset-bottom, 0px));
  padding-left: calc(1.5rem + env(safe-area-inset-left, 0px));
  padding-right: calc(1.5rem + env(safe-area-inset-right, 0px));
  position: relative;
}

.auth-card {
  width: 100%;
  max-width: 420px;
  background: rgba(255, 255, 255, 0.88);
  backdrop-filter: blur(18px);
  border: 1px solid rgba(255, 255, 255, 0.95);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-lg);
  padding: 2.2rem 1.9rem;
  position: relative;
  z-index: 1;
  animation: popIn 0.5s cubic-bezier(0.34, 1.56, 0.64, 1);
}

.auth-head {
  text-align: center;
  margin-bottom: 1.6rem;
}

.auth-head h1 {
  font-size: 2.1rem;
  background: linear-gradient(135deg, var(--pink-500), var(--purple-300));
  -webkit-background-clip: text;
  background-clip: text;
  color: transparent;
}

.auth-head p {
  font-size: 0.82rem;
  color: var(--text-soft);
  margin-top: 0.3rem;
}

.tabs {
  display: flex;
  background: var(--pink-50);
  border-radius: 999px;
  padding: 0.25rem;
  margin-bottom: 1.4rem;
}

.tabs button {
  flex: 1;
  padding: 0.5rem;
  border-radius: 999px;
  font-weight: 600;
  font-size: 0.85rem;
  color: var(--text-mid);
  transition: all 0.25s ease;
}

.tabs button.active {
  background: linear-gradient(135deg, var(--pink-400), var(--purple-300));
  color: var(--white);
  box-shadow: var(--shadow-sm);
}

.full {
  width: 100%;
  margin-top: 0.4rem;
}

.created-box {
  text-align: center;
}

.created-title {
  font-size: 1.15rem;
  margin-bottom: 0.4rem;
  color: var(--text-dark);
}

.created-box .muted {
  font-size: 0.82rem;
  color: var(--text-soft);
  line-height: 1.55;
}

.code-row {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  margin: 1rem 0 1.2rem;
}

.code-value {
  flex: 1;
  padding: 0.6rem 0.8rem;
  background: var(--pink-50);
  border: 1.5px dashed var(--pink-200);
  border-radius: var(--radius-sm);
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 1.05rem;
  font-weight: 700;
  letter-spacing: 0.08em;
  color: var(--text-dark);
}

.switch {
  text-align: center;
  font-size: 0.82rem;
  color: var(--text-soft);
  margin-top: 1.2rem;
}

.switch button {
  color: var(--pink-500);
  font-weight: 700;
  font-size: 0.82rem;
}

.switch button:hover {
  text-decoration: underline;
}

@media (max-width: 480px) {
  .auth-page {
    padding: 1rem 0.85rem;
    padding-top: calc(1rem + env(safe-area-inset-top, 0px));
    padding-bottom: calc(1rem + env(safe-area-inset-bottom, 0px));
    padding-left: calc(0.85rem + env(safe-area-inset-left, 0px));
    padding-right: calc(0.85rem + env(safe-area-inset-right, 0px));
  }

  .auth-card {
    padding: 1.7rem 1.25rem;
  }

  .auth-head h1 {
    font-size: 1.8rem;
  }

  .auth-head {
    margin-bottom: 1.2rem;
  }
}
</style>

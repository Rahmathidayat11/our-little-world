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

async function submit() {
  error.value = '';
  loading.value = true;

  try {
    if (mode.value === 'login') {
      await auth.login(username.value, password.value);
    } else {
      await auth.register(username.value, password.value, displayName.value, inviteCode.value);
    }

    const redirect = route.query.redirect;
    router.push(typeof redirect === 'string' ? redirect : { name: 'dashboard' });
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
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

      <form @submit.prevent="submit">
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

        <div v-if="mode === 'register'" class="field">
          <label for="inviteCode">Kode Pasangan</label>
          <input
            id="inviteCode"
            v-model="inviteCode"
            class="input"
            type="text"
            placeholder="Contoh: LOVE-7K2Q4M"
            autocomplete="off"
            required
          />
          <small class="muted">
            Website ini hanya untuk kita berdua. Kode berasal dari pasanganmu
            (contoh: LOVE-7K2Q4M). Tanpa kode yang benar, pendaftaran akan ditolak.
          </small>
        </div>

        <div class="field">
          <label for="username">Username</label>
          <input
            id="username"
            v-model="username"
            class="input"
            type="text"
            placeholder="Username kamu"
            autocomplete="username"
            required
          />
        </div>

        <div class="field">
          <label for="password">Password</label>
          <input
            id="password"
            v-model="password"
            class="input"
            type="password"
            placeholder="Minimal 6 karakter"
            :autocomplete="mode === 'login' ? 'current-password' : 'new-password'"
            required
          />
        </div>

        <button class="btn btn-primary full" type="submit" :disabled="loading">
          {{ loading ? 'Memproses...' : mode === 'login' ? 'Masuk' : 'Buat Akun' }}
        </button>
      </form>

      <p class="switch">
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

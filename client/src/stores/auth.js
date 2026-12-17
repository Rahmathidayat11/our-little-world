import { defineStore } from 'pinia';
import { ref, computed } from 'vue';
import { api } from '@/api/client';

/** Store autentikasi: login, register, restore sesi, dan logout (KF-01, KF-14). */
export const useAuthStore = defineStore('auth', () => {
  const user = ref(null);
  const token = ref(localStorage.getItem('olw_token') || null);
  const ready = ref(false);

  const isAuthenticated = computed(() => !!token.value && !!user.value);

  function setSession(payload) {
    user.value = payload.user;
    token.value = payload.token;
    localStorage.setItem('olw_token', payload.token);
    localStorage.setItem('olw_user', JSON.stringify(payload.user));
  }

  async function login(username, password) {
    const data = await api.post('/auth/login', { username, password }, { auth: false });
    setSession(data);
    return data.user;
  }

  /** Daftar tanpa kode pasangan → server membuat kode pasangan otomatis. */
  async function register(username, password, displayName, inviteCode) {
    const body = { username, password, display_name: displayName };
    if (inviteCode) body.invite_code = inviteCode;

    const data = await api.post('/auth/register', body, { auth: false });
    setSession(data);
    return data;
  }

  /** Pulihkan sesi dari token tersimpan saat aplikasi dimuat. */
  async function restore() {
    const savedUser = localStorage.getItem('olw_user');
    if (savedUser) {
      try {
        user.value = JSON.parse(savedUser);
      } catch {
        user.value = null;
      }
    }

    if (token.value) {
      try {
        const data = await api.get('/auth/me');
        user.value = data.user;
        localStorage.setItem('olw_user', JSON.stringify(data.user));
      } catch {
        clearSession();
      }
    }

    ready.value = true;
  }

  function updateUser(partial) {
    user.value = { ...user.value, ...partial };
    localStorage.setItem('olw_user', JSON.stringify(user.value));
  }

  function clearSession() {
    user.value = null;
    token.value = null;
    localStorage.removeItem('olw_token');
    localStorage.removeItem('olw_user');
  }

  /** KF-14 Logout: mengakhiri sesi dengan aman. */
  async function logout() {
    try {
      await api.post('/auth/logout', {});
    } catch {
      // Tetap bersihkan sesi lokal meskipun server tidak merespons.
    }
    clearSession();
  }

  return {
    user,
    token,
    ready,
    isAuthenticated,
    login,
    register,
    restore,
    updateUser,
    logout,
    clearSession,
  };
});

import { createApp } from 'vue';
import { createPinia } from 'pinia';
import App from './App.vue';
import router from './router';
import './styles/main.css';
import { useAuthStore } from './stores/auth';
import { useSeasonStore } from './stores/season';

const app = createApp(App);
const pinia = createPinia();

// Tanpa token, arahkan URL ke /login SEBELUM router melakukan navigasi awal.
// Kalau tidak, router tetap me-resolve komponen lazy halaman privat (AppLayout,
// DashboardView, dan chunk-nya) lalu membatalkannya saat guard redirect ke login
// — memunculkan deretan net::ERR_ABORTED di DevTools untuk chunk yang tak jadi dipakai.
if (!localStorage.getItem('olw_token') && window.location.pathname !== '/login') {
  const target = window.location.pathname + window.location.search;
  const query = target && target !== '/' ? `?redirect=${encodeURIComponent(target)}` : '';
  window.history.replaceState(null, '', `/login${query}`);
}

app.use(pinia);
app.use(router);

// Terapkan tema musiman sebelum aplikasi dirender agar tidak berkedip.
useSeasonStore().init();
// Pulihkan sesi login sebelum aplikasi dirender.
const auth = useAuthStore();
auth.restore().finally(() => {
  app.mount('#app');
});

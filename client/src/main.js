import { createApp } from 'vue';
import { createPinia } from 'pinia';
import App from './App.vue';
import router from './router';
import './styles/main.css';
import { useAuthStore } from './stores/auth';
import { useSeasonStore } from './stores/season';

const app = createApp(App);
const pinia = createPinia();

app.use(pinia);
app.use(router);

// Terapkan tema musiman sebelum aplikasi dirender agar tidak berkedip.
useSeasonStore().init();
// Pulihkan sesi login sebelum aplikasi dirender.
const auth = useAuthStore();
auth.restore().finally(() => {
  app.mount('#app');
});

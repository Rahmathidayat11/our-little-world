import { createRouter, createWebHistory } from 'vue-router';
import { useAuthStore } from '@/stores/auth';

const routes = [
  {
    path: '/login',
    name: 'login',
    component: () => import('@/views/LoginView.vue'),
    meta: { public: true, bare: true },
  },
  {
    path: '/',
    component: () => import('@/layouts/AppLayout.vue'),
    children: [
      { path: '', name: 'dashboard', component: () => import('@/views/DashboardView.vue') },
      { path: 'memories', name: 'memories', component: () => import('@/views/MemoriesView.vue') },
      { path: 'letters', name: 'letters', component: () => import('@/views/LettersView.vue') },
      { path: 'open-when', name: 'open-when', component: () => import('@/views/OpenWhenView.vue') },
      { path: 'daily-question', name: 'daily-question', component: () => import('@/views/DailyQuestionView.vue') },
      { path: 'activities', name: 'activities', component: () => import('@/views/ActivitiesView.vue') },
      { path: 'dates', name: 'dates', component: () => import('@/views/DatesView.vue') },
      { path: 'surprise', name: 'surprise', component: () => import('@/views/SurpriseView.vue') },
      { path: 'music', name: 'music', component: () => import('@/views/MusicView.vue') },
      { path: 'profile', name: 'profile', component: () => import('@/views/ProfileView.vue') },
    ],
  },
  { path: '/:pathMatch(.*)*', redirect: '/' },
];

const router = createRouter({
  history: createWebHistory(),
  routes,
  scrollBehavior() {
    return { top: 0 };
  },
});

/** Guard: halaman privat hanya untuk pengguna terautentikasi (KF-01). */
router.beforeEach((to) => {
  const auth = useAuthStore();

  if (!to.meta.public && !auth.isAuthenticated) {
    return { name: 'login', query: { redirect: to.fullPath } };
  }

  if (to.meta.public && auth.isAuthenticated) {
    return { name: 'dashboard' };
  }

  return true;
});

export default router;

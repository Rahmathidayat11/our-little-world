<script setup>
import { computed, onMounted, ref } from 'vue';
import { RouterView, useRouter } from 'vue-router';
import { useAuthStore } from '@/stores/auth';
import { useMusicStore } from '@/stores/music';
import { api } from '@/api/client';
import AppAvatar from '@/components/AppAvatar.vue';
import FloatingHearts from '@/components/FloatingHearts.vue';
import MusicMiniPlayer from '@/components/MusicMiniPlayer.vue';

const auth = useAuthStore();
const music = useMusicStore();
const router = useRouter();

const sidebarOpen = ref(false);

const navItems = [
  { name: 'dashboard', label: 'Dashboard' },
  { name: 'memories', label: 'Our Memories' },
  { name: 'letters', label: 'Love Letters' },
  { name: 'open-when', label: 'Open When' },
  { name: 'daily-question', label: 'Daily Question' },
  { name: 'activities', label: 'Shared Activities' },
  { name: 'dates', label: 'Important Dates' },
  { name: 'surprise', label: 'Special Surprise' },
  { name: 'music', label: 'Music Player' },
  { name: 'profile', label: 'Profile Settings' },
];

const displayName = computed(() => auth.user?.display_name || auth.user?.username || 'Sayang');

/** KF-14 Logout */
async function handleLogout() {
  await auth.logout();
  router.push({ name: 'login' });
}

/** Muat daftar lagu sekali agar musik bisa diputar dari mana saja (KF-11).
 *  Jangan ganti daftar putar bila lagu sedang diputar agar pemutaran tidak terhenti. */
onMounted(async () => {
  if (music.hasActivePlayback) return;
  try {
    const songs = await api.get('/songs');
    if (songs.length) music.setPlaylist(songs);
  } catch {
    // Abaikan bila daftar lagu belum tersedia.
  }
});
</script>

<template>
  <div class="layout">
    <FloatingHearts />

    <!-- Sidebar -->
    <aside class="sidebar" :class="{ open: sidebarOpen }">
      <div class="brand">
        <span class="brand-icon heartbeat" aria-hidden="true">
          <svg viewBox="0 0 24 24" width="26" height="26">
            <path
              fill="currentColor"
              d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"
            />
          </svg>
        </span>
        <div>
          <h1 class="brand-title script">Our Little World</h1>
          <p class="brand-sub">Rumah kecil kita berdua</p>
        </div>
      </div>

      <nav class="nav">
        <RouterLink
          v-for="item in navItems"
          :key="item.name"
          :to="{ name: item.name }"
          class="nav-item"
          active-class="active"
          @click="sidebarOpen = false"
        >
          <span>{{ item.label }}</span>
        </RouterLink>
      </nav>

      <div class="sidebar-footer">
        <RouterLink :to="{ name: 'profile' }" class="user-chip" @click="sidebarOpen = false">
          <AppAvatar
            :name="displayName"
            :user-id="auth.user?.id"
            :has-avatar="auth.user?.has_avatar"
            size="sm"
          />
          <div class="user-info">
            <strong>{{ displayName }}</strong>
            <small>@{{ auth.user?.username }}</small>
          </div>
        </RouterLink>
        <button class="btn btn-ghost btn-sm full" @click="handleLogout">Logout</button>
      </div>
    </aside>

    <div v-if="sidebarOpen" class="overlay" @click="sidebarOpen = false" />

    <!-- Konten utama -->
    <main class="content">
      <header class="topbar">
        <button class="menu-btn" aria-label="Buka menu" @click="sidebarOpen = !sidebarOpen">
          <svg viewBox="0 0 24 24" width="22" height="22" aria-hidden="true">
            <path fill="currentColor" d="M3 6h18v2H3zM3 11h18v2H3zM3 16h18v2H3z" />
          </svg>
        </button>
        <span class="topbar-title script">Our Little World</span>
        <MusicMiniPlayer />
      </header>

      <div class="page">
        <RouterView v-slot="{ Component }">
          <Transition name="fade" mode="out-in">
            <component :is="Component" />
          </Transition>
        </RouterView>
      </div>
    </main>
  </div>
</template>

<style scoped>
.layout {
  display: flex;
  min-height: 100vh;
  min-height: 100dvh;
  position: relative;
}

/* ---------- Sidebar ---------- */
.sidebar {
  width: 258px;
  flex-shrink: 0;
  background: rgba(255, 255, 255, 0.78);
  backdrop-filter: blur(16px);
  border-right: 1px solid rgba(255, 255, 255, 0.9);
  box-shadow: 2px 0 22px rgba(249, 107, 160, 0.07);
  display: flex;
  flex-direction: column;
  padding: 1.4rem 1rem;
  padding-top: calc(1.4rem + env(safe-area-inset-top, 0px));
  padding-bottom: calc(1.4rem + env(safe-area-inset-bottom, 0px));
  position: sticky;
  top: 0;
  height: 100vh;
  height: 100dvh;
  z-index: 20;
}

.brand {
  display: flex;
  align-items: center;
  gap: 0.7rem;
  padding: 0 0.4rem 1.2rem;
  border-bottom: 1.5px dashed var(--pink-200);
  margin-bottom: 1rem;
}

.brand-icon {
  display: inline-flex;
  color: var(--pink-400);
}

.brand-title {
  font-size: 1.35rem;
  background: linear-gradient(135deg, var(--pink-500), var(--purple-300));
  -webkit-background-clip: text;
  background-clip: text;
  color: transparent;
  line-height: 1.1;
}

.brand-sub {
  font-size: 0.7rem;
  color: var(--text-soft);
  margin-top: 2px;
}

.nav {
  display: flex;
  flex-direction: column;
  gap: 0.22rem;
  overflow-y: auto;
  flex: 1;
  padding-right: 2px;
}

.nav-item {
  display: flex;
  align-items: center;
  gap: 0.7rem;
  min-height: 44px;
  padding: 0.62rem 0.85rem;
  border-radius: 14px;
  font-size: 0.87rem;
  font-weight: 500;
  color: var(--text-mid);
  transition: background 0.22s, color 0.22s, transform 0.22s;
}

.nav-item:hover {
  background: var(--pink-50);
  color: var(--pink-500);
  transform: translateX(3px);
}

.nav-item.active {
  background: linear-gradient(135deg, var(--pink-400), var(--purple-300));
  color: var(--white);
  box-shadow: var(--shadow-sm);
}

.sidebar-footer {
  padding-top: 1rem;
  border-top: 1.5px dashed var(--pink-200);
  margin-top: 0.8rem;
  display: flex;
  flex-direction: column;
  gap: 0.6rem;
}

.user-chip {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.5rem;
  border-radius: 14px;
  transition: background 0.2s;
}

.user-chip:hover {
  background: var(--pink-50);
}

.user-info {
  display: flex;
  flex-direction: column;
  line-height: 1.25;
  overflow: hidden;
}

.user-info strong {
  font-size: 0.85rem;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.user-info small {
  font-size: 0.7rem;
  color: var(--text-soft);
}

.full {
  width: 100%;
}

/* ---------- Konten ---------- */
.content {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
}

.topbar {
  display: none;
  align-items: center;
  justify-content: space-between;
  gap: 0.8rem;
  padding: 0.8rem 1rem;
  padding-top: calc(0.8rem + env(safe-area-inset-top, 0px));
  padding-left: calc(1rem + env(safe-area-inset-left, 0px));
  padding-right: calc(1rem + env(safe-area-inset-right, 0px));
  background: rgba(255, 255, 255, 0.8);
  backdrop-filter: blur(14px);
  border-bottom: 1px solid rgba(255, 255, 255, 0.9);
  position: sticky;
  top: 0;
  z-index: 15;
}

.menu-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 44px;
  height: 44px;
  flex-shrink: 0;
  font-size: 1.3rem;
  color: var(--pink-500);
  border-radius: 12px;
}

.topbar-title {
  font-size: 1.2rem;
  color: var(--pink-500);
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.page {
  padding: 1.8rem 2rem 3rem;
  padding-bottom: calc(3rem + env(safe-area-inset-bottom, 0px));
  max-width: 1180px;
  width: 100%;
  margin: 0 auto;
  position: relative;
  z-index: 1;
}

.overlay {
  position: fixed;
  inset: 0;
  background: rgba(90, 61, 82, 0.3);
  z-index: 19;
}

/* ---------- Responsif ---------- */
@media (max-width: 900px) {
  .sidebar {
    position: fixed;
    left: 0;
    top: 0;
    transform: translateX(-100%);
    transition: transform 0.3s ease;
    padding-left: calc(1rem + env(safe-area-inset-left, 0px));
    width: min(84vw, 300px);
  }

  .sidebar.open {
    transform: translateX(0);
    box-shadow: 0 0 40px rgba(90, 61, 82, 0.18);
  }

  .topbar {
    display: flex;
  }

  .page {
    padding: 1.2rem 1rem 3rem;
    padding-left: calc(1rem + env(safe-area-inset-left, 0px));
    padding-right: calc(1rem + env(safe-area-inset-right, 0px));
    padding-bottom: calc(3rem + env(safe-area-inset-bottom, 0px));
  }
}
</style>

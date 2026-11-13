<script setup>
import { computed, onBeforeUnmount, onMounted } from 'vue';
import { confirmState, resolveConfirm } from '@/stores/confirm';
import AppIcon from '@/components/AppIcon.vue';

/**
 * Dialog konfirmasi bertema romantis, pengganti `window.confirm`.
 * Dipasang sekali di App.vue dan dikendalikan lewat store confirm.
 */
const state = confirmState;

const iconName = computed(() => (state.danger ? 'trash' : 'heart'));

function onKeydown(event) {
  if (!state.open) return;
  if (event.key === 'Escape') resolveConfirm(false);
  if (event.key === 'Enter') resolveConfirm(true);
}

onMounted(() => window.addEventListener('keydown', onKeydown));
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown));
</script>

<template>
  <Teleport to="body">
    <Transition name="confirm">
      <div v-if="state.open" class="confirm-backdrop" @click.self="resolveConfirm(false)">
        <div class="confirm" role="alertdialog" aria-modal="true">
          <div class="confirm-glow" aria-hidden="true"></div>

          <span class="confirm-icon" :class="{ danger: state.danger }">
            <AppIcon :name="iconName" :size="26" />
          </span>

          <h3 class="confirm-title">{{ state.title }}</h3>
          <p class="confirm-message">{{ state.message }}</p>

          <div class="confirm-actions">
            <button class="btn btn-ghost" @click="resolveConfirm(false)">
              {{ state.cancelText }}
            </button>
            <button
              class="btn"
              :class="state.danger ? 'btn-danger-solid' : 'btn-primary'"
              @click="resolveConfirm(true)"
            >
              {{ state.confirmText }}
            </button>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.confirm-backdrop {
  position: fixed;
  inset: 0;
  background: rgba(90, 61, 82, 0.34);
  backdrop-filter: blur(5px);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1.2rem;
  padding-top: calc(1.2rem + env(safe-area-inset-top, 0px));
  padding-right: calc(1.2rem + env(safe-area-inset-right, 0px));
  padding-bottom: calc(1.2rem + env(safe-area-inset-bottom, 0px));
  padding-left: calc(1.2rem + env(safe-area-inset-left, 0px));
  z-index: 200;
}

.confirm {
  position: relative;
  overflow: hidden;
  width: 100%;
  max-width: 380px;
  text-align: center;
  padding: 1.9rem 1.7rem 1.6rem;
  background: var(--cream);
  border: 1px solid rgba(255, 255, 255, 0.9);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-lg);
}

.confirm-glow {
  position: absolute;
  inset: -60% 20% auto;
  height: 180px;
  background: radial-gradient(circle, var(--glow-1) 0%, transparent 70%);
  pointer-events: none;
}

.confirm-icon {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 62px;
  height: 62px;
  margin-bottom: 0.9rem;
  border-radius: 50%;
  color: var(--white);
  background: linear-gradient(135deg, var(--pink-400), var(--purple-300));
  box-shadow: var(--shadow-md);
  animation: confirmPulse 1.9s ease-in-out infinite;
}

.confirm-icon.danger {
  background: linear-gradient(135deg, #ff9a9a, #f96ba0);
}

.confirm-title {
  position: relative;
  font-size: 1.2rem;
  margin-bottom: 0.45rem;
}

.confirm-message {
  position: relative;
  color: var(--text-mid);
  font-size: 0.9rem;
  line-height: 1.6;
}

.confirm-actions {
  position: relative;
  display: flex;
  justify-content: center;
  gap: 0.6rem;
  margin-top: 1.5rem;
}

.confirm-actions .btn {
  flex: 1;
  max-width: 150px;
}

.btn-danger-solid {
  background: linear-gradient(135deg, #ff8f8f, #f0567f);
  color: var(--white);
  box-shadow: var(--shadow-sm);
}

.btn-danger-solid:hover {
  box-shadow: var(--shadow-md);
  transform: translateY(-2px);
}

.confirm-enter-active,
.confirm-leave-active {
  transition: opacity 0.22s ease;
}

.confirm-enter-active .confirm,
.confirm-leave-active .confirm {
  transition: transform 0.28s cubic-bezier(0.34, 1.56, 0.64, 1), opacity 0.22s ease;
}

.confirm-enter-from,
.confirm-leave-to {
  opacity: 0;
}

.confirm-enter-from .confirm,
.confirm-leave-to .confirm {
  opacity: 0;
  transform: scale(0.9) translateY(14px);
}

@keyframes confirmPulse {
  0%, 100% { transform: scale(1); }
  50% { transform: scale(1.07); }
}
</style>

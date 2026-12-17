<script setup>
import { computed, onMounted, ref } from 'vue';
import { api } from '@/api/client';
import { useAuthStore } from '@/stores/auth';
import { formatDate, todayISO, toISODate } from '@/utils/date';
import AppAvatar from '@/components/AppAvatar.vue';
import AppIcon from '@/components/AppIcon.vue';

/** KF-07 Daily Question: pertanyaan harian dijawab kedua pengguna. */
const auth = useAuthStore();

const question = ref(null);
const answers = ref([]);
const selectedDate = ref(todayISO());
const draft = ref('');
const loading = ref(true);
const saving = ref(false);
const error = ref('');
const success = ref('');

const myAnswer = computed(() => answers.value.find((a) => a.user_id === auth.user?.id) || null);
const partnerAnswers = computed(() => answers.value.filter((a) => a.user_id !== auth.user?.id));
const isToday = computed(() => selectedDate.value === todayISO());

async function load() {
  loading.value = true;
  error.value = '';
  try {
    const data = await api.get(`/daily-question/today?date=${selectedDate.value}`);
    question.value = data.question;
    answers.value = data.answers;
    draft.value = data.my_answer?.answer || '';
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
}

async function submit() {
  if (!draft.value.trim()) {
    error.value = 'Jawaban tidak boleh kosong.';
    return;
  }

  saving.value = true;
  error.value = '';
  success.value = '';

  try {
    const data = await api.post('/daily-question/answer', {
      answer: draft.value,
      date: selectedDate.value,
    });
    answers.value = data.answers;
    success.value = 'Jawabanmu tersimpan';
    setTimeout(() => (success.value = ''), 2500);
  } catch (e) {
    error.value = e.message;
  } finally {
    saving.value = false;
  }
}

function shiftDate(days) {
  // `new Date('YYYY-MM-DD')` diparse sebagai UTC; tambah jam lokal agar
  // tanggal tidak bergeser sehari di zona waktu negatif.
  const d = new Date(`${selectedDate.value}T00:00:00`);
  d.setDate(d.getDate() + days);
  if (d > new Date()) return;
  selectedDate.value = toISODate(d);
  load();
}

onMounted(load);
</script>

<template>
  <div>
    <div class="page-header">
      <div>
        <h2 class="page-title">Daily Question</h2>
        <p class="page-subtitle">Satu pertanyaan setiap hari untuk lebih mengenal satu sama lain.</p>
      </div>
      <div class="date-nav">
        <button class="btn-icon" title="Hari sebelumnya" @click="shiftDate(-1)">
          <AppIcon name="chevronLeft" :size="18" />
        </button>
        <span class="date-pill">{{ isToday ? 'Hari ini' : formatDate(selectedDate) }}</span>
        <button class="btn-icon" title="Hari berikutnya" :disabled="isToday" @click="shiftDate(1)">
          <AppIcon name="chevronRight" :size="18" />
        </button>
      </div>
    </div>

    <div v-if="error" class="alert alert-error">{{ error }}</div>
    <div v-if="success" class="alert alert-success">{{ success }}</div>

    <div v-if="loading" class="empty">Memuat pertanyaan...</div>

    <template v-else-if="question">
      <div class="question-card card card-static">
        <span class="q-icon float"><AppIcon name="sparkle" :size="30" /></span>
        <p class="q-label">Pertanyaan {{ isToday ? 'hari ini' : formatDate(selectedDate) }}</p>
        <h3 class="q-text script">{{ question.question }}</h3>
      </div>

      <div class="answers-grid mt-2">
        <!-- Jawaban saya -->
        <div class="answer-card card card-static">
          <div class="answer-head">
            <AppAvatar
              :name="auth.user?.display_name"
              :user-id="auth.user?.id"
              :has-avatar="auth.user?.has_avatar"
              size="sm"
            />
            <strong>Jawabanmu</strong>
          </div>
          <textarea
            v-model="draft"
            class="textarea"
            placeholder="Tulis jawabanmu di sini..."
          />
          <button class="btn btn-primary mt-1" :disabled="saving" @click="submit">
            <AppIcon :name="myAnswer ? 'save' : 'heart'" :size="16" />
            {{ saving ? 'Menyimpan...' : myAnswer ? 'Perbarui Jawaban' : 'Simpan Jawaban' }}
          </button>
          <p v-if="myAnswer" class="muted mt-1">Terakhir diperbarui {{ formatDate(myAnswer.updated_at) }}</p>
        </div>

        <!-- Jawaban pasangan -->
        <div class="answer-card partner card card-static">
          <h4 class="answer-title">Jawaban Pasangan</h4>
          <div v-if="partnerAnswers.length" class="partner-list">
            <div v-for="a in partnerAnswers" :key="a.id" class="partner-item">
              <div class="answer-head">
                <AppAvatar
                  :name="a.author_name"
                  :user-id="a.user_id"
                  :has-avatar="a.author_has_avatar"
                  size="sm"
                />
                <strong>{{ a.author_name }}</strong>
              </div>
              <p class="partner-text">{{ a.answer }}</p>
            </div>
          </div>
          <div v-else class="empty">
            <span class="empty-emoji"><AppIcon name="heart" :size="34" /></span>
            <p>Pasanganmu belum menjawab hari ini.</p>
          </div>
        </div>
      </div>
    </template>
  </div>
</template>

<style scoped>
.date-nav {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.date-pill {
  font-size: 0.82rem;
  font-weight: 600;
  color: var(--pink-500);
  background: var(--pink-100);
  padding: 0.35rem 0.85rem;
  border-radius: 999px;
  min-width: 110px;
  text-align: center;
}

.question-card {
  text-align: center;
  background: linear-gradient(135deg, rgba(255, 255, 255, 0.95), rgba(255, 228, 238, 0.8));
  padding: 2rem 1.5rem;
}

.q-icon {
  display: inline-flex;
  color: var(--pink-400);
}

.q-label {
  font-size: 0.76rem;
  text-transform: uppercase;
  letter-spacing: 0.1em;
  color: var(--text-soft);
  margin: 0.5rem 0;
}

.q-text {
  font-size: 1.9rem;
  color: var(--pink-500);
  line-height: 1.35;
}

.answers-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
  gap: 1.1rem;
}

.answer-head {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  margin-bottom: 0.7rem;
}

.answer-head strong {
  font-size: 0.88rem;
}

.answer-title {
  font-size: 0.95rem;
  margin-bottom: 0.8rem;
}

.partner {
  background: linear-gradient(160deg, rgba(255, 255, 255, 0.95), rgba(240, 230, 255, 0.7));
}

.partner-list {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.partner-item {
  background: rgba(255, 255, 255, 0.7);
  border-radius: var(--radius-sm);
  padding: 0.8rem 0.9rem;
}

.partner-text {
  font-size: 0.88rem;
  line-height: 1.65;
  color: var(--text-dark);
  white-space: pre-wrap;
}

@media (max-width: 640px) {
  .answers-grid {
    grid-template-columns: 1fr;
    gap: 0.9rem;
  }

  .date-nav {
    justify-content: space-between;
    gap: 0.35rem;
  }

  .date-pill {
    min-width: 0;
    flex: 1;
    font-size: 0.78rem;
    padding: 0.3rem 0.5rem;
  }

  .question-card {
    padding: 1.5rem 1.1rem;
  }

  .q-text {
    font-size: 1.4rem;
  }
}
</style>

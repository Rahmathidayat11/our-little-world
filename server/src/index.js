import 'dotenv/config';
import express from 'express';
import cors from 'cors';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { initSchema, many, one } from './db.js';
import authRoutes from './routes/auth.js';
import memoryRoutes from './routes/memories.js';
import letterRoutes from './routes/letters.js';
import openWhenRoutes from './routes/openWhen.js';
import dailyQuestionRoutes from './routes/dailyQuestion.js';
import activityRoutes from './routes/activities.js';
import importantDateRoutes from './routes/importantDates.js';
import surpriseRoutes from './routes/surprises.js';
import songRoutes from './routes/songs.js';
import profileRoutes from './routes/profile.js';
import { requireAuth } from './middleware/auth.js';
import { todayISO } from './utils/date.js';

const app = express();
const PORT = process.env.PORT || 4000;

if (!process.env.JWT_SECRET) {
  console.warn(
    '[PERINGATAN] JWT_SECRET belum diatur. Salin .env.example menjadi .env dan isi nilai acak.'
  );
} else if (process.env.NODE_ENV === 'production' && process.env.JWT_SECRET.length < 32) {
  console.warn(
    '[PERINGATAN] JWT_SECRET di produksi sebaiknya minimal 32 karakter acak.'
  );
}

// Pada deploy satu layanan, frontend dan API berada di origin yang sama,
// sehingga CORS tidak diperlukan. Bila CLIENT_ORIGIN diisi (mis. saat
// memisahkan frontend), nilai itu yang dipakai.
const allowedOrigins = (process.env.CLIENT_ORIGIN || 'http://localhost:5173')
  .split(',')
  .map((o) => o.trim())
  .filter(Boolean);

app.use(cors({ origin: allowedOrigins }));
app.set('trust proxy', 1);
app.use(express.json({ limit: '10mb' }));

app.get('/api/health', (req, res) => {
  res.json({ status: 'ok', app: 'Our Little World' });
});

app.use('/api/auth', authRoutes);

app.use('/api/memories', memoryRoutes);
app.use('/api/letters', letterRoutes);
app.use('/api/open-when', openWhenRoutes);
app.use('/api/daily-question', dailyQuestionRoutes);
app.use('/api/activities', activityRoutes);
app.use('/api/important-dates', importantDateRoutes);
app.use('/api/surprises', surpriseRoutes);
app.use('/api/songs', songRoutes);
app.use('/api/profile', profileRoutes);

/** KF-02 Dashboard: ringkasan untuk halaman utama. */
app.get('/api/dashboard', requireAuth, async (req, res, next) => {
  try {
    const today = todayISO();
    const coupleId = req.user.couple_id;

    const [memories, letters, openWhen, activities, activitiesDone, importantDates, surprises] =
      await Promise.all([
        one('SELECT COUNT(*)::int AS n FROM memories WHERE couple_id = $1', [coupleId]),
        one('SELECT COUNT(*)::int AS n FROM letters WHERE couple_id = $1', [coupleId]),
        one('SELECT COUNT(*)::int AS n FROM open_when WHERE couple_id = $1', [coupleId]),
        one('SELECT COUNT(*)::int AS n FROM activities WHERE couple_id = $1', [coupleId]),
        one('SELECT COUNT(*)::int AS n FROM activities WHERE done = 1 AND couple_id = $1', [coupleId]),
        one('SELECT COUNT(*)::int AS n FROM important_dates WHERE couple_id = $1', [coupleId]),
        one('SELECT COUNT(*)::int AS n FROM surprises WHERE couple_id = $1', [coupleId]),
      ]);

    const counts = {
      memories: memories.n,
      letters: letters.n,
      open_when: openWhen.n,
      activities: activities.n,
      activities_done: activitiesDone.n,
      important_dates: importantDates.n,
      surprises: surprises.n,
    };

    const upcomingSurprises = await many(
      `SELECT id, title, reveal_date FROM surprises
       WHERE reveal_date >= $1 AND couple_id = $2 ORDER BY reveal_date ASC LIMIT 5`,
      [today, coupleId]
    );

    const upcomingDates = await many(
      'SELECT id, title, "date", type FROM important_dates WHERE couple_id = $1 ORDER BY "date" ASC LIMIT 5',
      [coupleId]
    );

    const recentMemories = await many(
      `SELECT id, title, memory_date,
              (photo IS NOT NULL AND photo <> '') AS has_photo
       FROM memories
       WHERE couple_id = $1
       ORDER BY COALESCE(NULLIF(memory_date, '')::date, created_at::date) DESC LIMIT 4`,
      [coupleId]
    );

    const partners = await many(
      `SELECT id, display_name,
              (avatar IS NOT NULL AND avatar <> '') AS has_avatar
       FROM users WHERE couple_id = $1 ORDER BY created_at ASC`,
      [coupleId]
    );

    res.json({ counts, upcomingSurprises, upcomingDates, recentMemories, partners, today });
  } catch (error) {
    next(error);
  }
});

// Endpoint API yang tidak dikenal tetap membalas JSON.
app.use('/api', (req, res) => {
  res.status(404).json({ error: 'Endpoint tidak ditemukan.' });
});

app.use((err, req, res, next) => {
  console.error(err);
  res.status(500).json({ error: 'Terjadi kesalahan pada server.' });
});

// Sajikan hasil build frontend (client/dist) bila ada, sehingga seluruh
// aplikasi berjalan dari satu layanan/port. Pada mode pengembangan, Vite
// yang menangani frontend dan bagian ini otomatis dilewati.
const __dirname = path.dirname(fileURLToPath(import.meta.url));
const clientDist = path.join(__dirname, '..', '..', 'client', 'dist');

if (fs.existsSync(clientDist)) {
  app.use(express.static(clientDist));

  // Semua rute non-API diarahkan ke index.html agar Vue Router bekerja.
  app.get('*', (req, res) => {
    res.sendFile(path.join(clientDist, 'index.html'));
  });
  console.log('[Frontend] Menyajikan client/dist melalui server ini.');
}

initSchema()
  .then(() => {
    app.listen(PORT, () => {
      console.log(`Our Little World API berjalan di http://localhost:${PORT}`);
    });
  })
  .catch((error) => {
    console.error('[Fatal] Gagal menyiapkan skema database:', error.message);
    process.exit(1);
  });

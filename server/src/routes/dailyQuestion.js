import express from 'express';
import { many, one } from '../db.js';
import { requireAuth } from '../middleware/auth.js';
import { questionForDate } from '../data/questions.js';
import { todayISO } from '../utils/date.js';

const router = express.Router();
router.use(requireAuth);

function todayStr() {
  return todayISO();
}

/**
 * Mengambil / membuat pertanyaan untuk tanggal tertentu.
 * Pertanyaan bersifat global (satu pertanyaan untuk satu tanggal),
 * tetapi jawaban selalu dipisah per pasangan.
 */
async function getOrCreateQuestion(dateStr) {
  // ON CONFLICT menjaga agar dua permintaan bersamaan tidak membuat duplikat.
  const question = await one(
    `INSERT INTO daily_questions (question, question_date)
     VALUES ($1, $2)
     ON CONFLICT (question_date) DO UPDATE SET question = daily_questions.question
     RETURNING *`,
    [questionForDate(dateStr), dateStr]
  );
  return question;
}

/** Jawaban satu pertanyaan untuk pasangan ini saja. */
async function answersFor(questionId, coupleId) {
  return many(
    `SELECT a.*, u.display_name AS author_name,
            (u.avatar IS NOT NULL AND u.avatar <> '') AS author_has_avatar
     FROM daily_answers a JOIN users u ON u.id = a.user_id
     WHERE a.question_id = $1 AND a.couple_id = $2
     ORDER BY a.updated_at ASC`,
    [questionId, coupleId]
  );
}

/**
 * KF-07 Daily Question: pertanyaan hari ini beserta jawaban kedua pengguna.
 * Query opsional ?date=YYYY-MM-DD untuk melihat pertanyaan hari lain.
 */
router.get('/today', async (req, res, next) => {
  try {
    const dateStr = req.query.date || todayStr();
    const question = await getOrCreateQuestion(dateStr);
    const answers = await answersFor(question.id, req.user.couple_id);
    const myAnswer = answers.find((a) => a.user_id === req.user.id) || null;

    res.json({ question, answers, my_answer: myAnswer });
  } catch (error) {
    next(error);
  }
});

/** Riwayat pertanyaan harian (jawaban milik pasangan ini). */
router.get('/history', async (req, res, next) => {
  try {
    const limit = Math.min(Number(req.query.limit) || 30, 100);
    const rows = await many('SELECT * FROM daily_questions ORDER BY question_date DESC LIMIT $1', [
      limit,
    ]);

    const withAnswers = [];
    for (const q of rows) {
      withAnswers.push({ ...q, answers: await answersFor(q.id, req.user.couple_id) });
    }

    res.json(withAnswers);
  } catch (error) {
    next(error);
  }
});

/** Menjawab pertanyaan harian (bisa diubah selama hari yang sama). */
router.post('/answer', async (req, res, next) => {
  try {
    const { answer, date } = req.body || {};
    if (!answer || !String(answer).trim()) {
      return res.status(400).json({ error: 'Jawaban tidak boleh kosong.' });
    }

    const dateStr = date || todayStr();
    const question = await getOrCreateQuestion(dateStr);

    await one(
      `INSERT INTO daily_answers (couple_id, question_id, user_id, answer)
       VALUES ($1, $2, $3, $4)
       ON CONFLICT (question_id, user_id)
       DO UPDATE SET answer = EXCLUDED.answer, updated_at = now()
       RETURNING id`,
      [req.user.couple_id, question.id, req.user.id, String(answer).trim()]
    );

    res.json({ question, answers: await answersFor(question.id, req.user.couple_id) });
  } catch (error) {
    next(error);
  }
});

export default router;

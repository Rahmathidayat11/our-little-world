/** Bank pertanyaan harian untuk fitur Daily Question (KF-07). */
export const QUESTION_POOL = [
  'Apa momen paling membahagiakan bersamaku minggu ini?',
  'Kalau kita bisa pergi ke mana saja besok, kamu mau ke mana?',
  'Apa hal kecil yang aku lakukan yang kamu suka?',
  'Lagu apa yang paling mengingatkanmu padaku?',
  'Apa impian yang paling ingin kamu wujudkan bersama?',
  'Sebutkan satu hal yang membuatmu merasa dicintai hari ini.',
  'Kalau hubungan kita sebuah film, apa judulnya?',
  'Apa kenangan pertama kita yang paling kamu ingat?',
  'Apa yang paling kamu rindukan saat kita berjauhan?',
  'Apa satu kebiasaan kita yang ingin kamu pertahankan selamanya?',
  'Bagaimana perasaanmu tentang kita hari ini?',
  'Apa hal yang ingin kamu pelajari bersamaku tahun ini?',
  'Makanan apa yang paling ingin kita masak bersama?',
  'Apa hal yang paling membuatmu bangga tentang kita?',
  'Kalau bisa mengulang satu hari bersamaku, hari mana yang kamu pilih?',
  'Apa hal yang paling kamu syukuri dari pasanganmu?',
  'Apa rencana kecil yang bisa kita lakukan akhir pekan ini?',
  'Kata apa yang paling menggambarkan kita?',
  'Apa mimpi masa kecilmu yang belum tercapai?',
  'Bagaimana aku bisa membuat harimu lebih baik besok?',
];

/** Mengambil pertanyaan untuk tanggal tertentu, deterministik berdasarkan tanggal. */
export function questionForDate(dateStr) {
  let hash = 0;
  for (let i = 0; i < dateStr.length; i += 1) {
    hash = (hash * 31 + dateStr.charCodeAt(i)) % 100000;
  }
  return QUESTION_POOL[hash % QUESTION_POOL.length];
}

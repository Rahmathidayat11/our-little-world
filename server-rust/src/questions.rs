//! Bank pertanyaan harian — identik dengan `server-python/app/data/questions.py`.

pub const QUESTION_POOL: [&str; 20] = [
    "Apa momen paling membahagiakan bersamaku minggu ini?",
    "Kalau kita bisa pergi ke mana saja besok, kamu mau ke mana?",
    "Apa hal kecil yang aku lakukan yang kamu suka?",
    "Lagu apa yang paling mengingatkanmu padaku?",
    "Apa impian yang paling ingin kamu wujudkan bersama?",
    "Sebutkan satu hal yang membuatmu merasa dicintai hari ini.",
    "Kalau hubungan kita sebuah film, apa judulnya?",
    "Apa kenangan pertama kita yang paling kamu ingat?",
    "Apa yang paling kamu rindukan saat kita berjauhan?",
    "Apa satu kebiasaan kita yang ingin kamu pertahankan selamanya?",
    "Bagaimana perasaanmu tentang kita hari ini?",
    "Apa hal yang ingin kamu pelajari bersamaku tahun ini?",
    "Makanan apa yang paling ingin kita masak bersama?",
    "Apa hal yang paling membuatmu bangga tentang kita?",
    "Kalau bisa mengulang satu hari bersamaku, hari mana yang kamu pilih?",
    "Apa hal yang paling kamu syukuri dari pasanganmu?",
    "Apa rencana kecil yang bisa kita lakukan akhir pekan ini?",
    "Kata apa yang paling menggambarkan kita?",
    "Apa mimpi masa kecilmu yang belum tercapai?",
    "Bagaimana aku bisa membuat harimu lebih baik besok?",
];

pub fn question_for_date(date_str: &str) -> &'static str {
    let len = QUESTION_POOL.len();
    if len == 0 {
        return "Apa hal yang paling kamu syukuri hari ini?";
    }
    let mut value: u64 = 0;
    for ch in date_str.chars() {
        value = (value * 31 + ch as u64) % 100_000;
    }
    QUESTION_POOL[(value as usize) % len]
}

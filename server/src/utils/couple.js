/**
 * Utilitas kode pasangan.
 *
 * Kode ini dibuat otomatis saat orang pertama mendaftar, lalu dibagikan
 * ke pasangannya. Siapa pun yang memasukkan kode ini saat mendaftar akan
 * langsung tergabung ke dunia pasangan tersebut.
 */

// Tanpa huruf/angka yang mudah tertukar (0/O, 1/I/L) agar mudah dibaca & diketik.
const ALPHABET = 'ABCDEFGHJKMNPQRSTUVWXYZ23456789';
const CODE_LENGTH = 6;
const PREFIX = 'LOVE';

/** Membuat kode pasangan acak, contoh: LOVE-7K2Q4M. */
export function generateCoupleCode() {
  let body = '';
  for (let i = 0; i < CODE_LENGTH; i += 1) {
    body += ALPHABET[Math.floor(Math.random() * ALPHABET.length)];
  }
  return `${PREFIX}-${body}`;
}

/**
 * Menyeragamkan kode yang diketik pengguna agar cocok dengan yang tersimpan.
 * Spasi diabaikan dan huruf dijadikan kapital.
 */
export function normalizeCoupleCode(value) {
  return String(value || '')
    .toUpperCase()
    .replace(/\s+/g, '');
}

/** Maksimal anggota dalam satu dunia pasangan. */
export const MAX_COUPLE_MEMBERS = 2;

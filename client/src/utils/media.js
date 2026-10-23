/**
 * Pembantu URL gambar.
 *
 * Foto disimpan di database sebagai base64, tetapi tidak lagi dikirim
 * bersama data daftar. Gambar diambil lewat endpoint terpisah supaya
 * browser dapat memuatnya bertahap dan meng-cache hasilnya.
 *
 * Karena tag <img> tidak bisa mengirim header Authorization, token JWT
 * disertakan sebagai query string. Endpointnya hanya menerima GET gambar.
 */

function withToken(path) {
  const token = localStorage.getItem('olw_token');
  return token ? `${path}?token=${encodeURIComponent(token)}` : path;
}

let avatarVersion = 0;
let photoVersion = 0;

/**
 * Menandai avatar telah berubah sehingga URL berikutnya memuat gambar baru.
 * Dipakai setelah pengguna mengunggah foto profil, karena respons avatar
 * di-cache lama oleh browser (immutable).
 */
export function bumpAvatarVersion() {
  avatarVersion += 1;
}

/** Menandai foto kenangan berubah agar cache browser diperbarui. */
export function bumpPhotoVersion() {
  photoVersion += 1;
}

/** URL foto kenangan. */
export function memoryPhotoUrl(id) {
  const base = withToken(`/api/memories/${id}/photo`);
  if (!photoVersion) return base;
  return `${base}${base.includes('?') ? '&' : '?'}v=${photoVersion}`;
}

/** URL foto profil pengguna. */
export function userAvatarUrl(id) {
  const base = withToken(`/api/profile/users/${id}/avatar`);
  if (!avatarVersion) return base;
  return `${base}${base.includes('?') ? '&' : '?'}v=${avatarVersion}`;
}

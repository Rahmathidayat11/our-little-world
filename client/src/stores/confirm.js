import { reactive } from 'vue';

/**
 * State dialog konfirmasi bertema, pengganti `window.confirm` bawaan browser
 * yang tampilannya tidak bisa disesuaikan dengan tema aplikasi.
 */
export const confirmState = reactive({
  open: false,
  title: '',
  message: '',
  confirmText: 'Hapus',
  cancelText: 'Batal',
  danger: true,
});

let resolver = null;

/**
 * Menampilkan dialog konfirmasi.
 * @returns {Promise<boolean>} true bila pengguna menekan tombol konfirmasi.
 */
export function confirmDialog({
  title = 'Konfirmasi',
  message = '',
  confirmText = 'Hapus',
  cancelText = 'Batal',
  danger = true,
} = {}) {
  Object.assign(confirmState, { title, message, confirmText, cancelText, danger, open: true });
  return new Promise((resolve) => {
    resolver = resolve;
  });
}

/** Menutup dialog dan menyelesaikan promise dengan pilihan pengguna. */
export function resolveConfirm(value) {
  if (!confirmState.open) return;
  confirmState.open = false;
  if (resolver) {
    resolver(value);
    resolver = null;
  }
}

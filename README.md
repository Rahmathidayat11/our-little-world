# Our Little World

Website privat untuk berdua: kenangan, surat, pertanyaan harian, tanggal penting, dan hal-hal kecil lainnya.

Dibangun dengan Vue 3 + Vite untuk tampilan, FastAPI untuk API, dan PostgreSQL (Neon) sebagai basis data. Frontend dan backend berjalan dalam satu container.

## Menjalankan lokal

```bash
npm --prefix client install
python -m pip install -r server-python/requirements.txt
npm run dev
```

## Konfigurasi

Salin `server-python/.env.example` menjadi `server-python/.env`, lalu isi `DATABASE_URL` dan `JWT_SECRET`.

## Deploy

Container disiapkan untuk Koyeb (Dockerfile, port **4000**). Variabel yang wajib diisi di layanan: `DATABASE_URL`, `DATABASE_SSL=true`, `JWT_SECRET`, dan `NODE_ENV=production`.

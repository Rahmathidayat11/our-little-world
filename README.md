# Our Little World

Website privat untuk berdua: kenangan, surat, pertanyaan harian, tanggal penting, dan hal-hal kecil lainnya.

- **Frontend:** Vue 3 + Vite (`client/`)
- **Backend:** Rust — Axum + sqlx (`server-rust/`)
- **Database:** PostgreSQL (Neon)

Frontend dan backend bisa berjalan dalam satu container (Dockerfile root), atau
dipisah: frontend statis di Vercel dan backend di Koyeb/Render.

## Menjalankan lokal

Butuh Rust (stable), Node 20+, dan PostgreSQL.

```bash
npm --prefix client install
cp .env.example .env      # isi DATABASE_URL & JWT_SECRET
npm run dev               # API di :4000, frontend di :5173
```

Perintah lain:

```bash
npm run build             # build frontend + binary release Rust
npm run start             # jalankan binary release
npm run bootstrap -- --username namamu --password rahasia123 --display-name "Namamu"
```

## Konfigurasi

Semua variabel lingkungan ada di `.env.example`. Yang wajib: `DATABASE_URL`
dan `JWT_SECRET` (minimal 32 karakter).

## Deploy

Ringkasan: `DEPLOY.md`. Container tunggal (Dockerfile, port **4000**) cocok
untuk Koyeb/Render/VPS; frontend juga bisa dipisah ke Vercel dengan
`vercel.json` yang me-rewrite `/api/*` ke backend.

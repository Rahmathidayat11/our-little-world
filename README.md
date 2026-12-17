# Our Little World

Website privat untuk berdua: kenangan, surat, pertanyaan harian, tanggal penting, dan hal-hal kecil lainnya. Satu akun berpasangan — akun kedua terhubung lewat **kode pasangan**.

- **Frontend:** Vue 3 + Vite + Pinia + Vue Router (`client/`)
- **Backend:** Rust — Axum 0.7 + SQLx 0.8 + JWT (`server-rust/`)
- **Database:** PostgreSQL (Neon / lokal)

Frontend dan backend bisa berjalan dalam **satu container** (Dockerfile di root, port `4000`), atau dipisah: frontend statis di Vercel dan backend di host container (Render/Railway/VPS).

---

## Fitur

| Halaman | Isi |
|---|---|
| Beranda | Ringkasan harian, hitungan hari bersama, pertanyaan hari ini |
| Kenangan | Foto + cerita, unggah gambar (maks. 12 MB/request) |
| Surat | Surat untuk pasangan, bisa ditandai favorit |
| Buka Saat... | Pesan yang isinya terkunci sampai tanggal tertentu |
| Pertanyaan Harian | Satu pertanyaan per hari (mengikuti `TIMEZONE`) |
| Aktivitas | Daftar hal yang ingin dilakukan bersama |
| Tanggal Penting | Pengingat ulang tahun/anniversary + hitung mundur |
| Kejutan | Kejutan dengan konten tersembunyi |
| Musik | Daftar lagu + mini player (tautan Spotify) |
| Profil | Avatar, bio, kode pasangan |

Tema musiman otomatis, animasi lembut, dan tampilan responsif untuk ponsel.

---

## Struktur Proyek

```
.
├── client/                  # Vue 3 + Vite
│   ├── src/
│   │   ├── api/             # wrapper fetch + penanganan 401
│   │   ├── components/      # komponen UI yang dipakai ulang
│   │   ├── layouts/         # kerangka halaman privat
│   │   ├── router/          # route + guard autentikasi
│   │   ├── stores/          # Pinia: auth, music, season, confirm
│   │   ├── utils/           # tanggal, gambar, media, spotify
│   │   └── views/           # halaman
│   └── vite.config.js
├── server-rust/             # Axum + SQLx
│   ├── src/
│   │   ├── api/             # handler per domain
│   │   ├── bin/bootstrap.rs # pembuat akun pertama
│   │   ├── config.rs        # pembacaan environment
│   │   ├── db.rs            # pool + inisialisasi skema
│   │   ├── jwt.rs           # pembuatan & verifikasi token
│   │   ├── rate_limit.rs    # pembatas percobaan per IP/user
│   │   ├── security.rs      # validasi input
│   │   └── main.rs          # router, CORS, static SPA
│   └── Cargo.toml
├── Dockerfile               # multi-stage: build Vue → build Rust → runtime slim
├── .env.example             # daftar variabel lingkungan
├── DEPLOY.md                # panduan deploy lengkap
└── package.json             # skrip orkestrasi (dev/build/start/bootstrap)
```

---

## Prasyarat

- **Rust** stable (2021 edition) + `cargo`
- **Node.js** 20+ dan npm
- **PostgreSQL** 14+ (lokal, atau gratis di https://neon.tech)

Di Windows, build `ring`/`rustls` butuh rantai tool MSVC (Visual Studio Build Tools).

---

## Menjalankan Lokal

```bash
npm --prefix client install
cp .env.example .env          # lalu isi DATABASE_URL & JWT_SECRET
npm run dev                   # API di http://localhost:4000, frontend di http://localhost:5173
```

Buat akun pertama (sekali saja). Perintah ini mencetak **kode pasangan**:

```bash
npm run bootstrap -- --username namamu --password rahasia123 --display-name "Namamu"
```

Pasanganmu memasukkan kode itu di halaman **Daftar** untuk terhubung.

### Skrip npm

| Perintah | Fungsi |
|---|---|
| `npm run dev` | Jalankan API + Vite bersamaan |
| `npm run dev:api` | Hanya backend (`cargo run`) |
| `npm run dev:client` | Hanya frontend (Vite, proxy `/api` ke `:4000`) |
| `npm run build` | Build frontend lalu binary Rust `--release` |
| `npm run start` | Jalankan binary release (menyajikan `client/dist`) |
| `npm run bootstrap` | Buat akun pertama + kode pasangan |

Skema database dibuat **otomatis** saat server start (`IF NOT EXISTS`), aman diulang tanpa menghapus data.

---

## Konfigurasi

Semua variabel dibaca dari `.env` di root (via `dotenvy`) atau environment host.

| Variabel | Default / contoh | Keterangan |
|---|---|---|
| `NODE_ENV` | `development` | `production` mengaktifkan validasi ketat `JWT_SECRET` |
| `PORT` | `4000` | Port HTTP (di-clamp 1–65535) |
| `JWT_SECRET` | — | **Wajib** di produksi, minimal 32 karakter acak |
| `JWT_EXPIRES_MINUTES` | `10080` | Masa berlaku token (menit), minimal 5 |
| `DATABASE_URL` | `postgresql://...` | Connection string PostgreSQL |
| `DB_POOL_MIN` | `1` | Koneksi minimum pool (0–10) |
| `DB_POOL_MAX` | `5` | Koneksi maksimum pool (2–20) |
| `CLIENT_ORIGIN` | `http://localhost:5173` | Origin frontend yang diizinkan CORS (pisahkan koma) |
| `LOG_LEVEL` | `DEBUG` | `INFO` \| `DEBUG` \| `WARNING` \| `ERROR` |
| `SERVE_CLIENT` | `true` | Sajikan hasil build frontend dari binary Rust |
| `DIST_DIR` | `client/dist` | Lokasi hasil build frontend |
| `TIMEZONE` | `Asia/Jakarta` | Zona waktu untuk perhitungan "hari ini" |

TLS database aktif lewat parameter connection string, mis. Neon:
`postgresql://user:pass@ep-xxx-pooler.ap-southeast-1.aws.neon.tech/neondb?sslmode=require`

Buat secret acak:

```powershell
-join ((48..57)+(97..102) | Get-Random -Count 64 | ForEach-Object {[char]$_})
```

```bash
openssl rand -hex 32
```

> `.env` **tidak** boleh di-commit — sudah ada di `.gitignore`. Yang masuk repo hanya `.env.example` tanpa nilai rahasia.

---

## API Singkat

Semua endpoint berawalan `/api`. Selain endpoint publik di bawah, wajib menyertakan
`Authorization: Bearer <token>` (atau `?token=` untuk `GET`, dipakai `<img src>`).

| Method & path | Keterangan |
|---|---|
| `GET /api/health`, `GET /api/ready` | Health check (publik) |
| `POST /api/auth/login`, `POST /api/auth/register` | Autentikasi (publik) |
| `GET /api/auth/me`, `POST /api/auth/logout` | Sesi saat ini |
| `/api/dashboard` | Ringkasan beranda |
| `/api/memories` | Kenangan + unggah foto (data URL base64) |
| `/api/letters` | Surat |
| `/api/open-when` | Pesan terjadwal |
| `/api/daily-question` | Pertanyaan harian |
| `/api/activities` | Aktivitas |
| `/api/important-dates` | Tanggal penting |
| `/api/surprises` | Kejutan |
| `/api/songs` | Lagu |
| `/api/profile` | Profil + kode pasangan |

Path `/api/*` yang tidak dikenal dibalas `404` JSON (bukan HTML SPA).

---

## Keamanan

- **JWT HS256**, token disimpan di `localStorage`; server menolak token kedaluwarsa/invalid.
- **Rate limit** per IP: login 10×/15 menit, register 10×/jam; unggahan 40×/10 menit per user. Penghitung di memori proses — restart mengosongkannya.
- **Validasi upload**: hanya `data:image/*` base64, batas body 12 MB, timeout request 60 detik.
- **CORS** hanya untuk origin di `CLIENT_ORIGIN`; header `X-Content-Type-Options: nosniff`; kompresi gzip aktif.
- **Isolasi data**: setiap query difilter `couple_id`, sehingga satu pasangan tidak bisa melihat data pasangan lain.

---

## Build & Deploy

### Satu container (disarankan)

```bash
docker build -t our-little-world .
docker run -d --name our-little-world -p 4000:4000 \
  -e NODE_ENV=production \
  -e JWT_SECRET='<secret 64 karakter>' \
  -e DATABASE_URL='postgresql://...' \
  -e TIMEZONE=Asia/Jakarta \
  our-little-world
```

Dockerfile multi-stage: `node:20-alpine` (build Vue) → `rust:1-slim-bookworm` (build binary) → `debian:bookworm-slim` (runtime, ±80 MB). Health check host: `GET /api/health`.

### Host container

Repo ini sudah siap diimpor langsung (Dockerfile di root, port `4000`):

| Host | Catatan |
|---|---|
| **Render** | Runtime Docker, plan Free, health check `/api/health`, region Singapore. Free tier tidur setelah ±15 menit idle. |
| **Railway** | Tanpa tidur, berbasis kredit. |
| **Fly.io / VPS** | Butuh kartu / sewa bulanan; paling fleksibel. |

### Frontend terpisah (Vercel)

Vercel **tidak bisa** menjalankan binary Rust — hanya menyajikan `client/dist`. Backend tetap butuh host container, lalu `/api/*` di-rewrite ke sana lewat `vercel.json`. Detail langkahnya ada di `DEPLOY.md`.

### Database

Neon tier gratis sudah cukup untuk pemakaian berdua. Tidak perlu membuat tabel manual — server membuat skema saat start. Untuk backup, gunakan fitur **Backups** Neon.

Panduan langkah demi langkah (termasuk domain sendiri dan pengaturan reverse proxy Nginx): **`DEPLOY.md`**.

---

## Catatan Repo

- `.env`, `node_modules/`, `client/dist/`, `server-rust/target/`, kunci privat, dan file database lokal sudah diabaikan `.gitignore`.
- Dependency manifest (`client/package-lock.json`, `server-rust/Cargo.lock`) **ikut** di-commit agar build reproducible.
- `.env.example` sengaja di-whitelist dan hanya berisi placeholder.

## Privasi

Proyek ini dibuat untuk pemakaian pribadi. Jangan menaruh data yang tidak ingin kamu simpan di server pihak ketiga.

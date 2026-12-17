# Panduan Deploy — Our Little World

Backend: **Rust (Axum + sqlx)**. Frontend: **Vue 3 + Vite**. Database: **PostgreSQL (Neon)**.

Dua pola deploy yang didukung:

```
A. Satu container (paling sederhana)
   Browser ──> https://domainmu.com
                    ├── /api/*  → binary Rust
                    └── sisanya → client/dist (Vue)

B. Terpisah (frontend Vercel + backend Koyeb)
   Browser ──> https://domainmu.vercel.app
                    ├── /api/*  → rewrite ke https://backend.koyeb.app
                    └── sisanya → static Vue
```

Vercel **tidak bisa** menjalankan binary Rust sebagai server; Vercel hanya
menyajikan frontend statis. Backend tetap butuh host yang menjalankan container
(Koyeb, Render, Fly.io, atau VPS).

---

## 1. Yang perlu disiapkan

- **GitHub** — repo proyek.
- **Akun Neon** (https://neon.tech) — PostgreSQL tier gratis.
- **Host backend** — Koyeb (https://koyeb.com), Render, atau VPS Docker.
- **Akun Vercel** (https://vercel.com) — khusus bila frontend dipisah.
- **Rust stable** hanya bila ingin build lokal; host yang membangun image dari `Dockerfile`.

### Variabel lingkungan

| Variabel | Contoh | Keterangan |
|---|---|---|
| `PORT` | `4000` | Biasanya diisi otomatis oleh host |
| `NODE_ENV` | `production` | Mengaktifkan validasi ketat (JWT_SECRET) |
| `JWT_SECRET` | string acak ≥ 32 karakter | **Wajib** di produksi |
| `JWT_EXPIRES_MINUTES` | `10080` | Masa berlaku token (menit), default 7 hari |
| `DATABASE_URL` | `postgresql://...` | **Wajib**, connection string Neon (host `-pooler`) |
| `DB_POOL_MIN` / `DB_POOL_MAX` | `1` / `5` | Ukuran pool koneksi |
| `CLIENT_ORIGIN` | `https://domainmu.com` | Origin frontend yang diizinkan (pisahkan koma) |
| `TIMEZONE` | `Asia/Jakarta` | Zona waktu "hari ini" (pertanyaan harian) |
| `LOG_LEVEL` | `INFO` | Level log |
| `SERVE_CLIENT` | `true` | Sajikan `client/dist` dari binary Rust |
| `DIST_DIR` | `client/dist` | Lokasi hasil build frontend |

> TLS database otomatis aktif bila `DATABASE_URL` memakai `sslmode=require`.

Buat `JWT_SECRET` acak:

```bash
openssl rand -hex 32     # Linux/Mac
```

```powershell
-join ((48..57)+(97..102) | Get-Random -Count 64 | ForEach-Object {[char]$_})
```

> Jangan commit `.env`. Sudah masuk `.gitignore`.

---

## 2. Membuat database Neon

1. Daftar di https://neon.tech → **Create project**.
2. Pilih region terdekat (mis. **Singapore**).
3. **Dashboard → Connect** → salin **Pooled connection**:
   ```
   postgresql://user:password@ep-xxx-pooler.ap-southeast-1.aws.neon.tech/neondb?sslmode=require
   ```
4. Tidak perlu membuat tabel manual — skema dibuat otomatis saat server start
   (idempoten, aman untuk restart berulang).

---

## 3. Deploy backend

### Opsi A — Koyeb (Docker)

1. Push proyek ke GitHub.
2. https://app.koyeb.com → **Create Service → GitHub** → pilih repo.
3. Builder: **Dockerfile**, port **4000**, health check `/api/health`.
4. Isi environment:
   ```
   NODE_ENV=production
   JWT_SECRET=<hasil generate>
   DATABASE_URL=<connection string Neon pooled>
   TIMEZONE=Asia/Jakarta
   ```
5. Deploy → catat URL `https://<service>-<org>.koyeb.app`.

### Opsi B — Render (Blueprint / Docker)

1. https://render.com → **New → Web Service** → pilih repo, runtime **Docker**.
2. Dockerfile di root, health check `/api/health`, port 4000.
3. Isi environment yang sama seperti di atas.

> Tier gratis Render tidur setelah ~15 menit idle; permintaan pertama butuh
> beberapa detik untuk bangun.

### Opsi C — VPS dengan Docker

```bash
git clone <repo> && cd our-little-world
docker build -t our-little-world .
docker run -d --name our-little-world --restart unless-stopped \
  -p 4000:4000 \
  -e NODE_ENV=production \
  -e JWT_SECRET=<hasil generate> \
  -e DATABASE_URL='postgresql://...' \
  -e TIMEZONE=Asia/Jakarta \
  our-little-world
```

Reverse proxy Nginx + HTTPS:

```nginx
server {
  listen 80;
  server_name domainmu.com;

  location / {
    proxy_pass http://127.0.0.1:4000;
    proxy_http_version 1.1;
    proxy_set_header Host $host;
    proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
    proxy_set_header X-Forwarded-Proto $scheme;
  }
}
```

```bash
sudo certbot --nginx -d domainmu.com
```

---

## 4. Deploy frontend ke Vercel

Frontend memanggil API lewat path relatif `/api`, jadi Vercel cukup me-rewrite
`/api/*` ke backend.

1. Buat `vercel.json` di root repo:

   ```json
   {
     "$schema": "https://openapi.vercel.sh/vercel.json",
     "buildCommand": "npm --prefix client run build",
     "outputDirectory": "client/dist",
     "framework": "vite",
     "rewrites": [
       {
         "source": "/api/(.*)",
         "destination": "https://BACKEND-ANDA.koyeb.app/api/$1"
       },
       { "source": "/((?!api/).*)", "destination": "/index.html" }
     ]
   }
   ```

   Ganti `https://BACKEND-ANDA.koyeb.app` dengan URL backend dari langkah 3.

2. Deploy:

   ```bash
   npx vercel --prod            # interaktif (login sekali)
   npx vercel --prod --token $env:VERCEL_TOKEN   # non-interaktif
   ```

   Atau di dashboard: **Add New → Project** → import repo → deploy.

3. Pastikan `CLIENT_ORIGIN` di backend memuat domain Vercel, mis.
   `CLIENT_ORIGIN=https://domainmu.vercel.app`, lalu redeploy backend.

> Karena `/api` di-proxy oleh Vercel, request tetap same-origin sehingga tidak
> ada masalah CORS pada browser.

---

## 5. Membuat akun pertama (sekali saja)

Jalankan dari komputer (Neon bisa diakses dari mana saja) atau dari shell host:

```powershell
$env:DATABASE_URL="postgresql://...neon.tech/neondb?sslmode=require"
$env:JWT_SECRET="<secret-yang-sama-dengan-host>"
npm run bootstrap -- --username namamu --password rahasia123 --display-name "Namamu"
```

Setara dengan binary langsung:

```bash
cd server-rust
cargo run --release --bin olw-bootstrap -- --username namamu --password rahasia123
```

Perintah ini mencetak **KODE PASANGAN** (contoh `LOVE-7K2Q4M`). Pasanganmu
memasukkannya di halaman **Daftar** untuk terhubung.

---

## 6. Setelah deploy — cek cepat

- `https://backend/api/health` → `{"status":"ok","app":"Our Little World"}`
- `https://domainmu.vercel.app/` → halaman login muncul.
- Login dengan akun hasil bootstrap → menu **Profil** menampilkan kode pasangan.
- Daftarkan akun kedua memakai kode tersebut → pastikan keduanya terhubung.
- Tambah satu kenangan (dengan foto), satu surat, satu aktivitas.

---

## 7. Domain sendiri

1. Deploy sampai mendapat URL host.
2. **Vercel:** Project → **Settings → Domains → Add** → ikuti record DNS.
3. **Koyeb:** Service → **Settings → Domains → Add** → arahkan CNAME.
4. HTTPS diterbitkan otomatis oleh kedua platform.
5. Bila domain frontend berubah, perbarui `CLIENT_ORIGIN` di backend.

---

## 8. Perawatan

- **Backup:** Neon menyimpan riwayat otomatis; gunakan fitur **Backups** untuk snapshot manual.
- **Restart aman:** skema dibuat ulang dengan `IF NOT EXISTS`, tidak menghapus data.
- **Rate limit:** login 10 percobaan / 15 menit per IP, register 10 / jam per IP,
  unggahan 40 / 10 menit per user. Penghitung disimpan di memori proses — restart
  server mengosongkannya.
- **Build ulang tanpa cache:** `docker build --no-cache -t our-little-world .`

---

## 9. Ringkasan perbandingan

| | Koyeb (container) | Render (container) | Vercel (frontend saja) |
|---|---|---|---|
| Menjalankan Rust | Ya | Ya | Tidak |
| Build | Docker otomatis | Docker otomatis | Static Vite |
| Database | Neon | Neon | — (lewat backend) |
| HTTPS & domain | Ya | Ya | Ya |
| Catatan | — | Tidur saat idle | Butuh backend terpisah |

Untuk pemakaian berdua: **frontend Vercel + backend Koyeb + Neon free** sudah cukup.

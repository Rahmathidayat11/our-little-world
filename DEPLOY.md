# Panduan Deploy — Our Little World

Aplikasi ini terdiri dari **satu project Vercel berisi dua service**:
`client` (Vue + Vite, statis) dan `server` (Express, API). Keduanya dibangun
terpisah tetapi berbagi satu domain, satu set environment variable, dan satu
deployment. Database-nya **PostgreSQL** di layanan gratis terpisah
(Supabase / Neon). Tidak perlu disk persisten, tidak perlu Docker, dan tidak
perlu install database di komputer sendiri.

```
Browser ──> https://domainmu.com  (Vercel: /api/* → server, sisanya → client)
                    │
                    └──> PostgreSQL cloud (Supabase / Neon)
```

---

## 1. Yang perlu disiapkan

### a. Akun & alat
- **GitHub** — repo proyek di-push ke sini sebelum deploy.
- **Akun Supabase** (https://supabase.com) **atau** **Neon** (https://neon.tech)
  — keduanya punya tier gratis untuk database PostgreSQL.
- **Akun Vercel** (https://vercel.com) **atau** **Render** (https://render.com)
  **atau** **Railway** (https://railway.app) — untuk menjalankan server Node.
  Vercel Hobby **tidak meminta kartu kredit**; Render sekarang meminta kartu
  untuk verifikasi akun baru.
- **Node.js 20+** dan `npm` hanya diperlukan bila ingin build/uji di komputer.
- **Git** untuk push kode.

Docker **tidak diperlukan**. Docker hanya dipakai untuk pengujian lokal dan
boleh dilewati sepenuhnya — pengujian bisa langsung memakai database cloud
gratis (lihat langkah 2c).

### b. Variabel lingkungan yang dipakai server

| Variabel | Contoh nilai | Keterangan |
|---|---|---|
| `PORT` | `4000` | Biasanya diisi otomatis oleh host |
| `JWT_SECRET` | string acak ≥ 32 karakter | **Wajib diganti** dari nilai dev |
| `JWT_EXPIRES_IN` | `7d` | Masa berlaku sesi login |
| `DATABASE_URL` | `postgresql://user:pass@host:5432/postgres` | **Wajib.** Connection string PostgreSQL |
| `DATABASE_SSL` | `true` | Wajib `true` untuk Supabase/Neon/Railway |
| `PG_POOL_MAX` | `5` | Jumlah koneksi pool (tier gratis kecil) |
| `CLIENT_ORIGIN` | `https://domainmu.com` | Opsional bila frontend & API satu domain |
| `NODE_ENV` | `production` | Mode produksi |

Buat `JWT_SECRET` acak:
```powershell
# PowerShell
-join ((48..57) + (65..90) + (97..122) | Get-Random -Count 48 | % {[char]$_})
```
```bash
# Linux/Mac
openssl rand -hex 32
```

---

## 2. Membuat database PostgreSQL

### Opsi A — Supabase (mudah, ada dashboard)
1. Daftar di https://supabase.com → **New project**.
2. Isi nama project, password database (simpan!), region terdekat
   (mis. **Southeast Asia (Singapore)**).
3. Setelah project jadi: **Project Settings → Database → Connection string →
   URI**. Salin nilainya, bentuknya:
   ```
   postgresql://postgres.xxxx:PASSWORD@aws-0-ap-southeast-1.pooler.supabase.com:6543/postgres
   ```
4. Ganti `[YOUR-PASSWORD]` dengan password yang tadi dibuat.
5. Gunakan **port 6543 (pooler)** agar hemat koneksi di tier gratis.

### Opsi B — Neon (ringan, cocok untuk serverless)
1. Daftar di https://neon.tech → **Create project**.
2. Pilih region terdekat, salin **Connection string**:
   ```
   postgresql://user:password@ep-xxx.ap-southeast-1.aws.neon.tech/neondb?sslmode=require
   ```
3. Bila tersedia, pilih connection string **Pooled connection**.

### c. Menguji di komputer tanpa Docker
Cukup arahkan `.env` lokal ke database cloud di atas:
```bash
cd server
copy .env.example .env
```
Isi `server/.env`:
```
DATABASE_URL=postgresql://...   # dari Supabase/Neon
DATABASE_SSL=true
JWT_SECRET=...                  # hasil generate
```
Lalu:
```bash
npm install
npm run bootstrap -- --username namamu --password rahasia123 --name "Namamu"
npm run dev
```
Skema tabel dibuat otomatis saat server pertama kali jalan. Tidak perlu
menjalankan SQL manual.

---

## 3. Deploy server

### Opsi A — Vercel Services (gratis, tanpa kartu kredit)

Proyek ini memakai **Vercel Services**: satu project, dua service, satu domain.
Semua pengaturan build ada di `vercel.json`, jadi tidak ada yang perlu diisi
manual di dashboard selain environment variable.

1. Push proyek ke GitHub.
2. [vercel.com](https://vercel.com) → masuk dengan GitHub → **Add New → Project**
   → **Import** repo ini. Biarkan semua pilihan build apa adanya.
3. `vercel.json` menentukan:
   - service `client` → folder `client/`, framework `vite`, output `client/dist`
   - service `server` → folder `server/`, framework `express`, entry
     `server/src/index.js`
   - `/api/*` → service `server`; semua path lain → service `client`
   - region `sin1` (Singapura, dekat dengan Neon) diatur per service bila perlu
4. Buka **Environment Variables**, isi (berlaku untuk kedua service):
   `DATABASE_URL`, `DATABASE_SSL=true`, `JWT_SECRET`, `JWT_EXPIRES_IN=7d`,
   `PG_POOL_MAX=5`, `CLIENT_ORIGIN=https://<nama-proyek>.vercel.app`.
5. **Deploy**. URL-nya berbentuk `https://<nama-proyek>.vercel.app`.
6. Buat akun pertama dari komputermu (langkah 4) — Vercel tidak menyediakan
   terminal/Shell. Database-nya sama (Neon), jadi aman dijalankan lokal.

> Catatan Vercel Services: service `server` bersifat **internal** dan hanya
> bisa diakses lewat rewrite `/api/*`; service `client` melayani sisanya.
> Frontend memanggil API dengan path relatif `/api`, sehingga tidak perlu
> binding antar-service dan tidak perlu variabel URL tambahan.
>
> Uji lokal seluruh service: `npx vercel dev` (butuh Vercel CLI).
>
> Batas ukuran satu request 4,5 MB — foto sudah dikompres di browser
> (maks. 1280 px, JPEG), jadi aman. Function bangun instan, tanpa jeda "tidur"
> seperti Render.

### Opsi B — Render (butuh kartu untuk verifikasi akun baru)

1. Push proyek ke GitHub.
2. [render.com](https://render.com) → **New → Blueprint** → pilih repo ini.
   Render membaca `render.yaml` (tanpa disk, memakai `DATABASE_URL`).
   Alternatif: **New → Web Service** lalu isi manual:
   - **Build Command**:
     ```
     npm install && npm --prefix server install && npm --prefix client install && npm --prefix client run build
     ```
   - **Start Command**: `npm --prefix server start`
   - **Health Check Path**: `/api/health`
3. Isi **Environment Variables**:
   `DATABASE_URL`, `DATABASE_SSL=true`, `JWT_SECRET`, `NODE_ENV=production`,
   `JWT_EXPIRES_IN=7d`, `PG_POOL_MAX=5`.
4. **Tidak perlu Persistent Disk.** Data tersimpan di PostgreSQL cloud.
5. Setelah deploy, buka **Shell** Render dan buat akun pertama (langkah 4).

> Catatan tier gratis Render: service "tidur" setelah ~15 menit tanpa
> kunjungan. Permintaan pertama setelah tidur butuh beberapa detik untuk
> bangun. Database tetap aman.

### Opsi C — Railway

1. Push ke GitHub → [railway.app](https://railway.app) → **New Project →
   Deploy from GitHub repo**. `railway.json` sudah berisi build & start command.
2. Tab **Variables**: `DATABASE_URL`, `DATABASE_SSL=true`, `JWT_SECRET`,
   `NODE_ENV=production`, `JWT_EXPIRES_IN=7d`, `PG_POOL_MAX=5`.
   (Bisa juga menambah **PostgreSQL** dari Railway sendiri lalu memakai
   `${{Postgres.DATABASE_URL}}`.)
3. **Settings → Networking → Generate Domain** untuk URL publik.
4. Buat akun pertama lewat tab **Shell** (langkah 4).

### Opsi D — VPS (Vultr, Contabo, DigitalOcean, dsb.)

1. Pasang Node.js 20+, `git`, dan (opsional) `nginx`.
2. Clone & build:
   ```bash
   git clone <repo> && cd our-little-world
   npm install
   npm --prefix server install
   npm --prefix client install
   npm --prefix client run build
   ```
3. Buat `server/.env`:
   ```
   PORT=4000
   NODE_ENV=production
   JWT_SECRET=<hasil openssl rand -hex 32>
   JWT_EXPIRES_IN=7d
   DATABASE_URL=postgresql://...
   DATABASE_SSL=true
   ```
4. Jalankan permanen dengan PM2:
   ```bash
   npm install -g pm2
   pm2 start "npm --prefix server start" --name our-little-world
   pm2 save && pm2 startup
   ```
5. Reverse proxy Nginx + HTTPS:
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

## 3e. Memakai domain sendiri (mis. `kayuku.web.id`)

Domain tidak perlu dikonfigurasi di kode. Cukup hubungkan domain ke project
Vercel, lalu arahkan DNS di tempat domain itu dibeli.

1. Deploy dulu sampai dapat URL `https://<nama-proyek>.vercel.app`.
2. Di dashboard Vercel: **Project → Settings → Domains → Add** →
   isi `kayuku.web.id`, lalu tambah juga `www.kayuku.web.id`.
3. Vercel menampilkan nilai DNS yang harus dipasang. Pilih salah satu cara:

   **Cara 1 — ganti nameserver (paling mudah).** Di panel registrar domain
   (tempat membeli `kayuku.web.id`), ubah nameserver menjadi:
   ```
   ns1.vercel-dns.com
   ns2.vercel-dns.com
   ```
   Setelah itu seluruh DNS diatur dari Vercel.

   **Cara 2 — tetap pakai DNS registrar.** Tambahkan dua record di panel DNS
   registrar, memakai nilai yang ditampilkan Vercel:
   | Type | Name | Value |
   |---|---|---|
   | A | `@` | IP yang ditampilkan Vercel (mis. `216.198.79.1`) |
   | CNAME | `www` | `cname.vercel-dns.com` |

4. Tunggu propagasi DNS (beberapa menit sampai beberapa jam). Di halaman
   **Domains**, status berubah menjadi *Valid Configuration* dan sertifikat
   HTTPS diterbitkan otomatis.
5. Perbarui Environment Variable `CLIENT_ORIGIN` menjadi
   `https://kayuku.web.id,https://www.kayuku.web.id`, lalu **Redeploy**
   (perubahan env hanya berlaku setelah deploy ulang).
6. Pilih domain utama (mis. `kayuku.web.id`) dan atur `www` agar
   redirect ke domain utama.

Uji: `https://kayuku.web.id/api/health` → `{"status":"ok","app":"Our Little World"}`.

> Domain `.id` (termasuk `.web.id`) harus sudah aktif di registrar dan
> nameserver-nya boleh diubah. Bila registrar tidak mengizinkan perubahan
> nameserver, pakai Cara 2.

---

## 4. Membuat akun pertama (WAJIB, sekali saja)

Setelah aplikasi terpasang, database masih kosong sehingga **belum ada kode
pasangan sama sekali**. Jalankan dari Shell host, atau dari komputermu bila
database-nya cloud (Neon/Supabase) — caranya sama karena `server/.env` menunjuk
ke database yang sama:

```bash
npm --prefix server run bootstrap -- --username namamu --password rahasia123 --name "Namamu"
```

Di VPS:
```bash
cd our-little-world/server
npm run bootstrap -- --username namamu --password rahasia123 --name "Namamu"
```

Perintah ini menampilkan **KODE PASANGAN** (contoh `LOVE-7K2Q4M`). Simpan kode
itu. Pasanganmu memasukkannya di halaman **Daftar** untuk langsung terhubung —
tanpa kode ini tidak ada yang bisa mendaftar.

> Bila PowerShell menelan argumen `--username ...`, gunakan variabel
> lingkungan sebagai gantinya:
> ```powershell
> $env:BOOTSTRAP_USERNAME='namamu'
> $env:BOOTSTRAP_PASSWORD='rahasia123'
> $env:BOOTSTRAP_NAME='Namamu'
> npm run bootstrap
> ```
> Untuk menghapus variabel setelah selesai: `Remove-Item Env:BOOTSTRAP_USERNAME`.

Melihat status tanpa mengubah apa pun:
```bash
npm --prefix server run bootstrap
```

---

## 5. Setelah deploy — cek cepat

- `https://domainmu.com/api/health` → `{"status":"ok","app":"Our Little World"}`
- `https://domainmu.com/` → halaman login muncul.
- Login dengan akun hasil bootstrap → menu **Profil** menampilkan kode pasangan.
- Daftarkan akun kedua memakai kode tersebut → pastikan keduanya terhubung.
- Coba tambah satu kenangan, satu surat, dan satu aktivitas.

---

## 6. Ringkasan perbandingan

| | Vercel (free) | Render (free) | Railway | VPS |
|---|---|---|---|---|
| Kemudahan | Termudah | Mudah | Mudah | Perlu setup |
| Butuh kartu kredit | Tidak | Ya (verifikasi) | Ya | Ya |
| Butuh disk persisten | Tidak | Tidak | Tidak | Tidak |
| Database | Supabase/Neon | Supabase/Neon | Supabase/Neon/Railway PG | Supabase/Neon |
| Domain kustom + HTTPS | Ya | Ya | Ya | Ya (Certbot) |
| Biaya | Gratis | Gratis (service tidur saat idle) | Kredit awal, lalu berbayar | Bulanan |
| Kontrol | Sedang | Sedang | Sedang | Penuh |

Untuk pemakaian berdua, **Vercel Hobby + Neon free** sudah cukup dan tidak
perlu membayar apa pun.

---

## 7. Catatan keamanan & perawatan

- **Jangan pernah** commit `.env` (sudah ada di `.gitignore`).
- `JWT_SECRET` di produksi harus berbeda dari nilai dev.
- Pendaftaran hanya lewat kode pasangan (maksimal 2 anggota per dunia).
- Data tiap pasangan terisolasi oleh `couple_id`.
- Backup: Supabase/Neon menyimpan backup otomatis. Untuk backup manual,
  gunakan fitur **Database → Backups** di dashboard masing-masing.
- Ingin mengosongkan data uji tanpa menghapus akun:
  ```bash
  npm --prefix server run reset            # pratinjau
  npm --prefix server run reset -- --confirm
  ```

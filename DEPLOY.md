# Panduan Deploy — Our Little World

Aplikasi ini terdiri dari **satu container**: frontend Vue dibangun saat build,
lalu dilayani oleh backend **FastAPI** dari folder `client/dist` pada domain
yang sama. Database-nya **PostgreSQL** (Neon). Tidak perlu dua project, tidak
perlu konfigurasi CORS tambahan, dan tidak perlu disk persisten.

```
Browser ──> https://domainmu.com
                 │
                 ├── /api/*  → FastAPI
                 └── sisanya → client/dist (Vue)
                        │
                        └──> PostgreSQL Neon
```

---

## 1. Yang perlu disiapkan

- **GitHub** — repo proyek di-push ke sini sebelum deploy.
- **Akun Neon** (https://neon.tech) — PostgreSQL tier gratis.
- **Akun Railway** (https://railway.app) **atau** **Render** (https://render.com)
  — keduanya bisa menjalankan image Docker.
- **Docker** hanya diperlukan bila ingin menguji image di komputer sendiri.
  Untuk deploy, host yang membangun image dari `Dockerfile`.

### Variabel lingkungan

| Variabel | Contoh | Keterangan |
|---|---|---|
| `PORT` | `4000` | Biasanya diisi otomatis oleh host |
| `NODE_ENV` | `production` | Mengaktifkan mode produksi |
| `JWT_SECRET` | string acak ≥ 32 karakter | **Wajib** di produksi |
| `JWT_EXPIRES_MINUTES` | `10080` | Masa berlaku token (menit), default 7 hari |
| `DATABASE_URL` | `postgresql://...` | **Wajib**, connection string Neon (host `-pooler`) |
| `DATABASE_SSL` | `true` | Wajib `true` untuk Neon |
| `DB_POOL_MIN` / `DB_POOL_MAX` | `1` / `5` | Ukuran pool koneksi |
| `DB_COMMAND_TIMEOUT` | `15` | Batas waktu satu query (detik) |
| `CLIENT_ORIGIN` | `https://domainmu.com` | Opsional bila frontend & API satu domain |
| `TIMEZONE` | `Asia/Jakarta` | Zona waktu "hari ini" (pertanyaan harian) |
| `LOG_LEVEL` | `INFO` | Level log |
| `SERVE_CLIENT` | `true` | Sajikan `client/dist` dari FastAPI |

Buat `JWT_SECRET` acak:

```powershell
# PowerShell
python -c "import secrets;print(secrets.token_hex(32))"
```

```bash
# Linux/Mac
openssl rand -hex 32
```

> Jangan pernah commit `.env`. File itu sudah masuk `.gitignore`.

---

## 2. Membuat database Neon

1. Daftar di https://neon.tech → **Create project**.
2. Pilih region terdekat (mis. **Singapore**).
3. Buka **Dashboard → Connect** dan salin **Pooled connection**:
   ```
   postgresql://user:password@ep-xxx-pooler.ap-southeast-1.aws.neon.tech/neondb?sslmode=require
   ```
4. Gunakan host yang mengandung **`-pooler`** agar hemat koneksi.
5. Tidak perlu membuat tabel manual. Skema dibuat otomatis saat server
   pertama kali start (idempoten, aman untuk restart berulang).

---

## 3. Deploy

### Opsi A — Railway (paling singkat)

1. Push proyek ke GitHub.
2. https://railway.app → **New Project → Deploy from GitHub repo** → pilih repo.
3. Railway membaca `railway-python.json` dan membangun image dari `Dockerfile`
   secara otomatis.
4. Tab **Variables**, isi:
   ```
   NODE_ENV=production
   JWT_SECRET=<hasil generate>
   DATABASE_URL=<connection string Neon pooled>
   DATABASE_SSL=true
   DB_POOL_MAX=5
   TIMEZONE=Asia/Jakarta
   ```
5. **Settings → Networking → Generate Domain** untuk mendapat URL publik.
6. Buka tab **Shell** (atau jalankan dari komputer, lihat langkah 4) untuk
   membuat akun pertama.

### Opsi B — Render

1. Push proyek ke GitHub.
2. https://render.com → **New → Blueprint** → pilih repo ini.
   Render membaca `render-python.yaml` (`runtime: docker`).
3. Saat diminta, isi `DATABASE_URL`, `JWT_SECRET`, dan `CLIENT_ORIGIN`
   (nilai bertanda `sync: false`).
4. Setelah deploy, buka **Shell** Render dan jalankan langkah 4.

Alternatif manual: **New → Web Service**, pilih **Docker** sebagai runtime,
`Dockerfile` di root, health check `/api/health`.

> Catatan tier gratis Render: service tidur setelah ~15 menit tanpa kunjungan.
> Permintaan pertama setelah tidur butuh beberapa detik untuk bangun.
> Database tetap aman.

### Opsi C — VPS dengan Docker

```bash
git clone <repo> && cd our-little-world
docker build -t our-little-world .
docker run -d --name our-little-world --restart unless-stopped \
  -p 4000:4000 \
  -e NODE_ENV=production \
  -e JWT_SECRET=<hasil generate> \
  -e DATABASE_URL='postgresql://...' \
  -e DATABASE_SSL=true \
  -e TIMEZONE=Asia/Jakarta \
  our-little-world
```

Lalu pasang reverse proxy Nginx + HTTPS:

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

## 4. Membuat akun pertama (WAJIB, sekali saja)

Database baru belum punya kode pasangan, sehingga belum ada jalan masuk.
Jalankan **satu kali** dari komputer (database Neon bisa diakses dari mana saja)
atau dari Shell host:

```powershell
cd server-python
$env:DATABASE_URL="postgresql://...neon.tech/neondb?sslmode=require"
$env:DATABASE_SSL="true"
$env:JWT_SECRET="<secret-yang-sama-dengan-host>"
python -m app.scripts.bootstrap --username namamu --password rahasia123 --name "Namamu"
```

Perintah ini menampilkan **KODE PASANGAN** (contoh `LOVE-7K2Q4M`). Simpan kode
itu; pasanganmu memasukkannya di halaman **Daftar** untuk terhubung.

Melihat status tanpa mengubah apa pun:

```powershell
python -m app.scripts.bootstrap
```

> Bootstrap hanya berjalan bila database belum punya pasangan sama sekali.
> Ini mencegah pembuatan dunia baru tanpa sengaja.

---

## 5. Setelah deploy — cek cepat

- `https://domainmu.com/api/health` → `{"status":"ok","app":"Our Little World"}`
- `https://domainmu.com/` → halaman login muncul.
- Login dengan akun hasil bootstrap → menu **Profil** menampilkan kode pasangan.
- Daftarkan akun kedua memakai kode tersebut → pastikan keduanya terhubung.
- Coba tambah satu kenangan (dengan foto), satu surat, dan satu aktivitas.

---

## 6. Domain sendiri

1. Deploy dulu sampai mendapat URL host.
2. Di dashboard host: **Settings → Domains → Add** → isi domainmu.
3. Pasang record DNS yang diminta (biasanya `CNAME` ke host, atau
   `A` ke IP yang diberikan).
4. Tunggu propagasi; HTTPS diterbitkan otomatis.
5. Bila memakai domain terpisah dari frontend, perbarui `CLIENT_ORIGIN` menjadi
   `https://domainmu.com` lalu redeploy.

---

## 7. Perawatan

- **Mengosongkan data uji tanpa menghapus akun:**
  ```powershell
  cd server-python
  python -m app.scripts.reset_data            # pratinjau
  python -m app.scripts.reset_data --confirm  # benar-benar menghapus
  ```
  Akun yang dipertahankan bisa diatur lewat `KEEP_USERNAMES=bunga,kibou`.
- **Backup:** Neon menyimpan riwayat otomatis. Untuk backup manual, gunakan
  fitur **Backups** di dashboard Neon.
- **Restart aman:** skema dibuat ulang dengan `IF NOT EXISTS`, tidak menghapus
  data.
- **Login dibatasi** 10 percobaan / 15 menit per IP dan per kombinasi
  IP+username; unggahan 40 / 10 menit. Bila terkena "Terlalu banyak percobaan",
  tunggu 15 menit atau restart server (penghitung disimpan di memori proses).

---

## 8. Ringkasan perbandingan

| | Railway | Render | VPS |
|---|---|---|---|
| Kemudahan | Termudah | Mudah | Perlu setup |
| Build | Docker otomatis | Docker otomatis | Docker manual |
| Butuh kartu kredit | Ya | Ya (verifikasi) | Ya |
| Database | Neon | Neon | Neon |
| Domain kustom + HTTPS | Ya | Ya | Ya (Certbot) |
| Biaya | Kredit awal, lalu berbayar | Gratis (tidur saat idle) | Bulanan |

Untuk pemakaian berdua, **Railway/Render + Neon free** sudah cukup.

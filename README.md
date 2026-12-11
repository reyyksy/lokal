# 🗂 LAN File Explorer (Rust Edition)

Server berbagi file berbasis browser untuk jaringan lokal (**LAN**), ditulis ulang sepenuhnya menggunakan **Rust** (`tokio` + `hyper`) dengan antarmuka web modern (tema terang & gelap otomatis), transfer streaming chunk 4 MB langsung ke disk tanpa membebani RAM, serta manajemen akun dan isolasi direktori ketat berbasis role.

---

## ✨ Fitur Utama

| Fitur | Keterangan |
|-------|------------|
| **High-Speed Streaming** | Upload dan download menggunakan streaming buffer **4 MB** langsung ke disk serta mendukung HTTP `Range` request (resume download) |
| **Rust Engine Native** | Performa tinggi, ringan di RAM, tanpa runtime eksternal saat binary sudah dikompilasi |
| **Antarmuka Modern (Light & Dark)** | Desain UI baru yang responsif di desktop maupun ponsel, mendukung mode terang & gelap otomatis |
| **Progress Widget Real-Time** | Menampilkan nama file, persentase, kecepatan transfer, kecepatan rata-rata, dan estimasi waktu selesai (ETA) |
| **Background Job Copy / Cut / Paste** | Operasi salin dan pindah tetap berjalan di server meski halaman browser di-refresh |
| **Upload Drag & Drop** | Seret dan lepas file langsung ke browser atau gunakan tombol pilih file |
| **Info Detail File** | Panel properti lengkap (nama, tipe, ukuran, path, tanggal) — shortcut `Alt + Enter` |
| **Manajemen Akun & RBAC** | Login wajib dengan 6 tingkat hak akses dan pembatasan folder per pengguna |
| **Traffic Log Persisten** | Seluruh aktivitas pengguna dicatat ke `traffic.log` dan tetap tersimpan meski server di-restart |

---

## 📋 Tutorial Pemasangan dari Awal (Step-by-Step)

Ikuti langkah-langkah berikut dari awal hingga server siap digunakan di jaringan lokal Anda.

### Langkah 1: Install Git dan Rust (Cargo)

Pastikan **Git** dan **Rust** sudah terpasang di komputer/server Anda.

#### Di Linux (Debian / Ubuntu / Arch / Fedora) & macOS:
```bash
# 1. Install Git & compiler C (dibutuhkan linker Rust)
# Debian / Ubuntu:
sudo apt update && sudo apt install -y git build-essential curl

# Arch Linux:
# sudo pacman -S git base-devel curl

# Fedora:
# sudo dnf install -y git gcc curl

# 2. Install Rust & Cargo via rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 3. Aktifkan environment Cargo di terminal saat ini
source "$HOME/.cargo/env"

# 4. Pastikan instalasi berhasil
rustc --version
cargo --version
```

#### Di Windows:
1. Install **Git for Windows** dari [https://git-scm.com](https://git-scm.com/).
2. Unduh dan jalankan **rustup-init.exe** dari [https://rustup.rs](https://rustup.rs/) (pilih opsi default `1`).
3. Buka ulang **Command Prompt** atau **PowerShell**, lalu verifikasi dengan `cargo --version`.

---

### Langkah 2: Clone Repository

```bash
git clone https://github.com/reyyksy/lokal.git
cd lokal
```

---

### Langkah 3: Beri Izin Eksekusi Script (Linux / macOS)

Cukup dilakukan sekali setelah `git clone`:

```bash
chmod +x start.sh manage.sh
```

---

### Langkah 4: Jalankan Server dengan `./start.sh`

Jalankan script utama:

```bash
./start.sh
```

**Apa yang terjadi saat pertama kali dijalankan?**
1. `start.sh` memeriksa apakah binary release sudah ada.
2. Jika belum ada, script otomatis menjalankan `cargo build --release` untuk mengompilasi aplikasi (proses ini hanya terjadi sekali di awal).
3. Folder `./shared` otomatis dibuat sebagai direktori root penyimpanan file.
4. Akun administrator default otomatis dibuat jika `users.json` belum ada.
5. Server langsung aktif dan siap diakses pada port **3000**.

> **Di Windows:** Klik dua kali file `start.bat` atau jalankan `start.bat` di terminal.

---

### Langkah 5: Akses dari Browser & Login Awal

Buka browser di perangkat Anda atau perangkat lain yang terhubung ke Wi-Fi / LAN yang sama:

| Akses | URL |
|-------|-----|
| Dari Komputer Server | `http://localhost:3000` |
| Dari HP / Laptop Lain di LAN | `http://<IP-Server>:3000` *(alamat IP langsung ditampilkan di terminal saat server berjalan)* |

#### Akun Login Bawaan:
- **Username:** `admin`
- **Password:** `admin123`

> **Penting:** Segera ganti password bawaan menggunakan `./manage.sh` setelah login pertama kali.

---

## 🛠 Manajemen Lengkap dengan `./manage.sh`

Untuk mengatur akun pengguna, hak akses direktori, melihat *traffic log*, atau menjalankan server lewat menu interaktif, gunakan `./manage.sh`:

```bash
./manage.sh
```

Menu yang tersedia di `./manage.sh`:
1. **Jalankan Server** (port `3000`)
2. **Kelola Akun, Hak Akses & Traffic Log** (Tambah user, ubah role, ganti password/username, hapus user, lihat riwayat aktivitas)
3. **Build Ulang Binary** (`cargo build --release` jika ada perubahan kode sumber)
4. **Keluar**

### Perintah Cepat CLI via `./manage.sh` (Tanpa Menu Interaktif)

```bash
./manage.sh list                                 # Lihat semua user terdaftar
./manage.sh add budi rahasia123 read_only        # Tambah user baru dengan role read_only
./manage.sh add ani sandi456 dir_read_write foto # Tambah user khusus folder 'foto'
./manage.sh passwd admin passwordbaru123         # Ganti password akun
./manage.sh delete budi                          # Hapus akun
```

> **Di Windows:** Gunakan `manage.bat` untuk membuka menu manajemen yang sama.

---

## 📁 Struktur Proyek

```text
lokal/
├── Cargo.toml                # Konfigurasi proyek & dependensi Rust
├── Cargo.lock                # Lockfile versi dependensi
├── start.sh                  # Launcher langsung jalankan server (Linux/macOS)
├── manage.sh                 # Menu manajemen akun, role, log & server (Linux/macOS)
├── start.bat                 # Launcher langsung jalankan server (Windows)
├── manage.bat                # Menu manajemen akun, role, log & server (Windows)
├── README.md                 # Dokumentasi instalasi & panduan lengkap
├── .gitignore                # Pengecualian target/, users.json, traffic.log, shared/
├── shared/                   # Folder bawaan yang dibagikan di jaringan LAN
└── src/
    ├── main.rs               # HTTP server, streaming upload/download, background job
    ├── auth.rs               # Hashing scrypt, manajemen sesi, validasi RBAC
    ├── ui.rs                 # Antarmuka web modern (light/dark mode)
    └── bin/
        └── manage_account.rs # Aplikasi CLI manajemen user & traffic log
```

*(File `users.json` dan `traffic.log` akan otomatis dibuat saat aplikasi pertama kali dijalankan.)*

---

## 🔐 Role & Isolasi Direktori (RBAC)

Setiap akun dapat diatur tingkat aksesnya melalui `./manage.sh`:

| Role | Hak Akses |
|------|-----------|
| `admin` | Baca & tulis seluruh direktori |
| `read_only` | Lihat & unduh semua file/folder, tidak bisa upload/ubah/hapus |
| `dir_read_only` | Hanya bisa melihat & mengunduh isi folder yang ditentukan admin |
| `dir_read_write` | Hanya bisa membaca & menulis di folder yang ditentukan admin |
| `read_all_write_dir` | Bisa melihat semua folder, tetapi hanya bisa upload/hapus di folder tertentu |
| `blocked` | Akun dinonaktifkan total, tidak bisa login |

---

## 📊 Lalu Lintas Pengguna (Traffic Log)

Semua aktivitas tercatat secara otomatis ke `traffic.log` dalam format JSON per baris:

- `LOGIN` / `LOGOUT`
- `BUKA_FOLDER` / `BUKA_FILE` / `VIEW_INFO`
- `UNDUH` / `UPLOAD`
- `SALIN (Copy)` / `PINDAHKAN (Move)` / `BUAT_FOLDER` / `HAPUS`
- `AKSES_FILE` (percobaan akses ditolak `403 Forbidden`)

---

## ⚙️ Konfigurasi Kustom (Opsional)

Anda dapat mengubah port atau lokasi folder yang dibagikan menggunakan environment variable tanpa perlu mengedit kode Rust:

```bash
PORT=8080 SHARED_DIR=/mnt/data/sharing ./start.sh
```

| Variabel | Default | Keterangan |
|----------|---------|------------|
| `PORT` | `3000` | Port jaringan tempat server berjalan |
| `SHARED_DIR` | `./shared` | Direktori root file yang dibagikan |

---

## 📋 Lisensi

MIT — bebas digunakan, dimodifikasi, dan didistribusikan.

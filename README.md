<p align="center">
  <img src="dashboard/src/assets/logo.png" alt="Logo Hariku" width="96">
</p>

<h1 align="center">Hariku</h1>

<p align="center">
  Pencatat aktivitas komputer lokal untuk Linux GNOME, mencatat aplikasi yang dibuka, fokus dan folder project, musik yang didengar, dan waktu laptop menyala, semuanya tersimpan lokal tanpa cloud.
</p>

<p align="center">
  <a href="https://github.com/Great-YUDZZ/Hariku/releases/tag/v1.1"><img src="https://img.shields.io/github/v/release/Great-YUDZZ/Hariku?color=1161FF&style=flat-square" alt="Versi rilis"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Great-YUDZZ/Hariku?color=FCBA01&style=flat-square" alt="Lisensi MIT"></a>
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust"></a>
  <a href="https://tauri.app"><img src="https://img.shields.io/badge/Tauri%20v2-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri v2"></a>
  <a href="https://react.dev"><img src="https://img.shields.io/badge/React%2019-20232A?style=flat-square&logo=react&logoColor=61DAFB" alt="React 19"></a>
  <a href="https://www.typescriptlang.org"><img src="https://img.shields.io/badge/TypeScript-3178C6?style=flat-square&logo=typescript&logoColor=white" alt="TypeScript"></a>
  <a href="https://sqlite.org"><img src="https://img.shields.io/badge/SQLite-003B57?style=flat-square&logo=sqlite&logoColor=white" alt="SQLite"></a>
  <a href="https://www.gnome.org"><img src="https://img.shields.io/badge/GNOME%2048-4A86CF?style=flat-square&logo=gnome&logoColor=white" alt="GNOME 48"></a>
  <a href="https://www.kernel.org"><img src="https://img.shields.io/badge/Linux-000000?style=flat-square&logo=linux&logoColor=white" alt="Linux"></a>
</p>

## Fitur

- Mencatat semua aplikasi yang dibuka pengguna beserta ikonnya dan berapa lama aplikasi itu sudah terbuka, termasuk aplikasi di latar belakang yang sedang berjalan sebagai proses aplikasi.
- Mencatat fokus aplikasi dan judul window lewat ekstensi GNOME Shell, sehingga folder project yang dibuka di Zed, Antigravity, dan VS Code bisa diringkas per folder dengan durasi fokusnya.
- Mencatat musik dari player MPRIS seperti Brave, termasuk PWA YouTube Music, lengkap dengan cover lagu, judul, artis, dan durasi dengarnya.
- Menghitung waktu laptop menyala, rentang aktif, waktu idle, dan total fokus per hari dan per bulan, semuanya ditampilkan dalam jam dan menit saja.
- Dashboard bento vivid dengan enam card utama, animasi kotak melebar saat dihover, dan modal detail yang terbuka lewat double-click pada card.
- Timeline aktivitas setahun gaya kontribusi dengan dropdown tahun, streak aktif, progres aplikasi, dan breakdown aplikasi dalam bentuk radar.
- Kontrol privasi berupa pause perekaman, daftar aplikasi privat yang judul window-nya tidak disimpan, dan penghapusan data per hari atau per aplikasi.

## Cara pasang dari rilis

Unduh tarball rilis terbaru dari [halaman rilis](https://github.com/Great-YUDZZ/Hariku/releases/tag/v1.1). Tarball ini adalah pemasangan lengkap yang berisi daemon, dashboard, ekstensi GNOME, dan unit systemd sekaligus. Rilis v1.1 menggantikan v1.0 yang sempat menyediakan paket `.deb` dan AppImage berisi dashboard saja tanpa daemon pencatat, sehingga paket-paket itu tidak lagi diterbitkan. Verifikasi unduhan dengan `sha256sum -c SHA256SUMS` bila checksum ikut diunduh.

Pemasangan lengkap yang direkomendasikan memakai tarball, karena tarball berisi daemon, dashboard, ekstensi GNOME, unit systemd, dan script pasang dalam satu paket:

```bash
tar xzf hariku-v1.0-linux-x86_64.tar.gz
cd hariku-v1.0-linux-x86_64
./scripts/install.sh
```

Setelah itu logout dan login satu kali agar ekstensi GNOME termuat penuh, lalu periksa dengan `hariku status` dan `hariku today`. Dashboard bisa dibuka dari menu aplikasi dengan nama Hariku atau dari terminal dengan perintah `hariku-dashboard`.

## Cara pasang dari source

```bash
git clone https://github.com/Great-YUDZZ/Hariku.git
cd Hariku
./scripts/install.sh
```

Script yang sama juga bisa dipakai untuk memperbarui pemasangan dari source. Opsi `--no-build` memakai binary release yang sudah ada dan `--no-start` hanya mengaktifkan service untuk login berikutnya tanpa menyalakannya sekarang. Pencopotan dilakukan dengan `./scripts/uninstall.sh`, dan data lokal tetap disimpan kecuali flag `--purge-data` diberikan.

## Pemakaian singkat

```bash
hariku today                  # ringkasan hari ini
hariku month 2026-12          # ringkasan bulan tertentu
hariku status                 # status daemon dan musik yang sedang diputar
hariku pause                  # menjeda perekaman
hariku resume                 # melanjutkan perekaman
hariku private add keepassxc  # judul window aplikasi ini tidak akan disimpan
hariku delete --day 2026-12-28
hariku note "catatan hari ini" --mood senang
```

## Tech stack

| Komponen | Teknologi | Fungsi |
| --- | --- | --- |
| Daemon dan CLI | Rust, Tokio, zbus, rusqlite | Merekam fokus, proses, musik, dan interval sistem ke SQLite lokal. |
| Ekstensi GNOME | JavaScript GJS untuk GNOME Shell 48 | Membaca fokus window, judul window, idle, dan lock di sesi Wayland. |
| Dashboard | Tauri v2, React 19, TypeScript, Vite, Tailwind CSS v4 | Menampilkan bento vivid, kalender custom, timeline, dan modal detail. |
| Tipografi | Outfit, Plus Jakarta Sans, Space Mono | Judul dan angka besar, teks isi, dan label durasi yang tabular. |
| Autostart | systemd user service | Menjalankan daemon sejak login tanpa jendela terminal yang terbuka. |
| Rilis | GitHub Actions | Membangun tarball pemasangan lengkap dari tag versi. |

## Struktur folder

```text
Hariku/
├── .github/workflows/release.yml      # Workflow rilis otomatis dari tag versi ke halaman GitHub Release.
├── dashboard/                         # Aplikasi desktop Tauri untuk menampilkan data.
│   ├── src/                           # Frontend React berisi layout bento, kalender, timeline, dan modal detail.
│   ├── src-tauri/                     # Backend Tauri yang membaca SQLite dan meneruskan kontrol ke daemon.
│   ├── index.html                     # Shell HTML tempat frontend dimuat.
│   ├── package.json                   # Dependensi dan script frontend.
│   └── vite.config.ts                 # Konfigurasi server pengembangan Vite pada port 1420.
├── docs/                              # Dokumentasi teknis lengkap proyek.
├── gnome-extension/hariku_tracker/    # Ekstensi GNOME Shell pelacak fokus, judul, idle, dan lock di Wayland.
├── scripts/
│   ├── install.sh                     # Memasang binary, unit systemd, ekstensi, dan dashboard dari tarball bila tersedia.
│   ├── package-release.sh             # Mengemas tarball rilis dari binary yang sudah dibangun.
│   └── uninstall.sh                   # Mencopot Hariku dengan data yang dipertahankan secara default.
├── src/                               # Kode daemon Rust dan CLI dalam satu binary.
│   ├── main.rs                        # Entry point CLI untuk daemon, laporan, dan kontrol.
│   ├── daemon.rs                      # Loop utama daemon, soket event dan kontrol, serta agregator.
│   ├── bus.rs                         # Polling MPRIS, sinyal login1, dan watcher proses lewat D-Bus dan loop /proc.
│   ├── tracker.rs                     # State machine fokus, musik, dan proses yang bisa diuji unit.
│   ├── db.rs                          # Skema SQLite, migrasi, dan query laporan hari, bulan, dan tahun.
│   ├── models.rs                      # Struktur data sesi fokus, musik, proses, dan interval aktivitas.
│   ├── protocol.rs                    # Kontrak JSON soket event dan soket kontrol.
│   ├── config.rs                      # Path XDG, konfigurasi, dan helper waktu lokal.
│   ├── icons.rs                       # Resolusi ikon aplikasi dan cover musik menjadi data URI.
│   └── lib.rs                         # Root library yang dipakai bersama CLI dan dashboard.
├── systemd/hariku.service             # Unit systemd user agar daemon autostart sejak login.
├── tests/fake_mpris_player.py         # Fake player MPRIS sungguhan untuk pengujian pencatatan musik.
├── Cargo.toml                         # Manifest crate daemon dan dependensinya.
├── CHANGELOG.md                       # Catatan perubahan untuk setiap versi rilis.
├── LICENSE                            # Lisensi MIT yang dipakai proyek ini.
└── README.md                          # Gambaran umum, pemasangan, dan panduan pengembang.
```

## Panduan pengembang

Panduan lengkap untuk menjalankan Hariku dari source, memasang ekstensi versi pengembangan, menjalankan pengujian, dan menerbitkan rilis baru ada di [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md). Ringkasannya: daemon dijalankan dengan `cargo run -- daemon`, dashboard frontend dibangun dengan `npm run build` di folder `dashboard`, dashboard desktop dijalankan dengan `npm run tauri dev`, dan seluruh unit test Rust dijalankan dengan `cargo test`.

Konvensi kode di repo ini adalah kode modular dengan komentar inline yang pendek, maksimal dua baris per blok dan tanpa em dash. Setiap perubahan fitur sebaiknya disertai pengujian yang relevan dan pembaruan dokumentasi di folder `docs`.

## Dokumentasi

- [Indeks dokumentasi](docs/README.md)
- [Arsitektur](docs/ARCHITECTURE.md)
- [API soket dan command](docs/API.md)
- [Skema database dan ERD](docs/ERD.md)
- [Panduan pemasangan](docs/INSTALL.md)
- [Panduan pemakaian](docs/USAGE.md)
- [Ekstensi GNOME](docs/GNOME_EXTENSION.md)
- [Dashboard dan desain](docs/DASHBOARD.md)
- [Panduan pengembang](docs/DEVELOPMENT.md)
- [Pengujian](docs/TESTING.md)
- [Troubleshooting](docs/TROUBLESHOOTING.md)

## Privasi

Semua data tersimpan lokal di SQLite pada mesin pengguna sendiri, tanpa cloud dan tanpa jaringan keluar. Hariku tidak merekam isi ketikan, tidak merekam isi layar, dan tidak menyimpan judul window untuk aplikasi yang ditandai privat. Perekaman bisa dijeda kapan saja dan data bisa dihapus per hari atau per aplikasi lewat CLI.

## Persyaratan dan batasan

Membutuhkan Linux x86_64 dengan GNOME Shell 48 untuk pelacakan fokus di Wayland, dan player musik yang mengekspos MPRIS untuk pencatatan musik. Ekstensi GNOME perlu dimuat ulang lewat satu kali logout dan login setelah pemasangan atau setelah kodenya berubah. Konteks browser adalah judul window, bukan domain per tab, dan dashboard hanya menyediakan mode terang pada versi ini.

## Lisensi

Hariku dirilis di bawah lisensi MIT, lihat [LICENSE](LICENSE).

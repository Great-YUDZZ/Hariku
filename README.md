# Hariku

Hariku adalah aplikasi pencatat aktivitas komputer lokal untuk Linux GNOME (Wayland/X11). Aplikasi ini mencatat seberapa lama tiap aplikasi dipakai beserta konteks judul window-nya, lagu apa saja yang didengar dari player MPRIS (termasuk PWA YouTube Music di Brave) beserta durasi dengarnya, kapan laptop menyala, kapan idle, terkunci, dan sleep, lalu menyajikannya sebagai laporan harian, bulanan, CLI, dan dashboard bento desktop.

Semua data tersimpan lokal di SQLite pada mesin sendiri. Tidak ada cloud, tidak ada jaringan keluar, dan tidak ada perekaman isi ketikan.

## Fitur

- Durasi pemakaian per aplikasi, jumlah segmen fokus, dan judul window terakhir sebagai konteks (misalnya project yang sedang dibuka di editor).
- Musik dari MPRIS: top lagu dan artis per hari dan per bulan, total menit didengar, jumlah play, skip (pindah lagu sebelum selesai), selesai natural, dan replay.
- Interval sistem: total aktif, idle, terkunci, dan sleep per hari; jam pertama dan terakhir aktif; total jam laptop menyala.
- Laporan bulanan: hari aktif, aplikasi terlama, lagu dan artis terlaris, total menit musik.
- Jurnal harian singkat dengan mood opsional.
- Privasi: pause perekaman, daftar aplikasi privat yang judul window-nya dibuang sebelum disimpan, dan hapus data per hari atau per aplikasi.

## Quick start

```bash
git clone https://github.com/Great-YUDZZ/Hariku.git
cd Hariku
./scripts/install.sh
```

Lalu logout dan login lagi satu kali supaya ekstensi GNOME Shell aktif di Wayland, kemudian periksa dengan `hariku status` dan `hariku today`.

Dashboard desktop bisa dijalankan dari folder `dashboard/` dengan `npm install` lalu `npm run tauri dev`. Lihat `docs/DASHBOARD.md`, termasuk catatan khusus filesystem exFAT.

## Stack singkat

- Daemon dan CLI: Rust, Tokio, zbus, rusqlite (SQLite), clap.
- Ekstensi GNOME Shell 48: JavaScript GJS, sinyal Meta dan idle monitor.
- Dashboard: Tauri v2, React 19, TypeScript, Tailwind CSS v4, font Space Grotesk dan Space Mono.
- Autostart: systemd user service sejak login.

## Dokumentasi

Semua dokumentasi ada di folder `docs/`:

- `docs/README.md`: indeks dokumentasi.
- `docs/ARCHITECTURE.md`: arsitektur dan aliran data.
- `docs/API.md`: kontrak soket event, soket kontrol, CLI, dan command Tauri.
- `docs/ERD.md`: diagram relasi entity dan definisi tabel SQLite.
- `docs/INSTALL.md`: pemasangan dan pencopotan.
- `docs/USAGE.md`: cara memakai CLI dan kontrol privasi.
- `docs/GNOME_EXTENSION.md`: cara kerja ekstensi pendamping Wayland.
- `docs/DASHBOARD.md`: desain bento, menjalankan dashboard, token warna dan tipografi.
- `docs/TESTING.md`: matriks pengujian dan cara menjalankannya ulang.
- `docs/TROUBLESHOOTING.md`: masalah umum dan solusinya.

## Status dan batasan jujur

- Ekstensi GNOME saat ini menargetkan GNOME Shell 48. Update besar GNOME bisa meminta pembaruan kecil pada ekstensi.
- Pencatatan musik bergantung pada player yang mengekspos MPRIS. Verifikasi otomatis di repo ini memakai fake player sungguhan di session bus, dan pada probe multi-player player Brave nyata yang sedang memutar lagu juga tercatat benar berdampingan. Lihat `docs/TESTING.md`.
- Konteks browser adalah judul window, bukan domain per tab. Domain akurat membutuhkan extension browser terpisah dan belum termasuk v1.
- Dashboard v1 adalah mode terang. Mode gelap belum dibuat.

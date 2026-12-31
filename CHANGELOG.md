# Changelog

Semua perubahan penting Hariku dicatat di berkas ini. Formatnya mengikuti Keep a Changelog, dan nomor versi internal memakai semver tiga angka, sedangkan nama tag dan rilis publiknya memakai bentuk pendek seperti v1.0.

## [1.1.0] - 2026-12-31

### Diperbaiki

- Script pemasangan di dalam tarball rilis sekarang selalu executable setelah pengemasan.
- Logo aplikasi kini transparan tanpa background putih, baik di dalam aplikasi maupun pada ikon paketnya.

### Berubah

- Aset `.deb` dan AppImage dihapus dari rilis karena keduanya hanya berisi dashboard tanpa daemon pencatat, sehingga aplikasi terlihat tidak merekam apa pun setelah dipasang. Pemasangan lengkap sekarang selalu lewat tarball rilis yang berisi daemon, dashboard, ekstensi GNOME, dan unit systemd sekaligus.

## [1.0.0] - 2026-12-28

Rilis publik pertama Hariku.

### Ditambahkan

- Daemon Rust pencatat aktivitas lokal yang berjalan di background lewat systemd user service sejak login, dengan database SQLite lokal tanpa cloud.
- Pelacakan fokus aplikasi dan judul window di GNOME Wayland melalui ekstensi GNOME Shell pendamping, termasuk status idle, kunci layar, dan sleep.
- Pencatatan semua aplikasi yang dibuka pengguna berdasarkan proses, dengan filter untuk layanan latar belakang bawaan, lengkap dengan ikon aplikasinya.
- Pencatatan musik dari MPRIS termasuk PWA YouTube Music di Brave, dengan cover lagu, durasi dengar, dan batasan skip memakai definisi pindah lagu sebelum selesai.
- Laporan harian dan bulanan di CLI dan dashboard, termasuk ringkasan laptop menyala, rentang aktif, idle, total fokus, dan hari aktif.
- Dashboard bento vivid dengan enam card utama, animasi hover melebar, modal detail lewat double-click, kalender custom bertema, dan section bawah berisi timeline aktivitas setahun, streak aktif, progres aplikasi, dan breakdown aplikasi.
- Pengelompokan folder project dari judul window Zed, Antigravity, dan VS Code untuk durasi fokus minimal sepuluh menit.
- Kontrol privasi di CLI berupa pause perekaman, daftar aplikasi privat yang judul window-nya tidak disimpan, dan penghapusan data per hari atau per aplikasi.

### Catatan rilis

- Membutuhkan Linux dengan GNOME Shell 48. Setelah pemasangan, logout dan login satu kali diperlukan agar ekstensi Shell termuat penuh pada sesi Wayland.
- Musik hanya tercatat dari player yang mengekspos MPRIS. Konteks browser adalah judul window, bukan domain per tab.
- Dashboard versi ini adalah mode terang. Mode gelap belum tersedia.

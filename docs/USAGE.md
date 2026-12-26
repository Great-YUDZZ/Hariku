# Cara Memakai Hariku

## Perintah utama

```bash
hariku daemon                 # menjalankan daemon pencatat (dipakai systemd)
hariku status                 # status perekaman, fokus kini, dan lagu yang sedang diputar
hariku today                  # ringkasan hari ini
hariku today --json           # ringkasan hari ini sebagai JSON
hariku month                  # ringkasan bulan berjalan
hariku month 2026-11          # ringkasan November 2026
hariku month 2026-11 --json
```

Tanpa subcommand apa pun, binary juga menjalankan daemon. Bentuk ini yang dipakai unit systemd dan tidak perlu dipakai manual sehari-hari.

## Pause dan resume

```bash
hariku pause
hariku resume
```

Saat dijeda, daemon menutup semua segmen yang sedang terbuka dan tidak mencatat fokus, judul, maupun musik baru. Status pause disimpan di database sehingga tetap berlaku setelah daemon restart sampai dilanjutkan lagi. Tombol yang sama juga tersedia pada tile Sedang Berlangsung di dashboard.

## Aplikasi privat

```bash
hariku private list
hariku private add keepassxc
hariku private remove keepassxc
```

Aplikasi privat tetap dihitung durasinya, tetapi judul window-nya dibuang sebelum disimpan ke database. Ini berguna untuk aplikasi pengelola kata sandi atau halaman sensitif. Daftar ini berlaku untuk segmen yang dibuka setelah aplikasi ditambahkan. Judul lama yang sudah tersimpan sebelumnya tidak ikut terhapus, gunakan `hariku delete --app` bila ingin membersihkannya.

Perintah privat, pause, resume, dan delete butuh daemon yang sedang berjalan karena harus mengubah keadaan tracker yang hidup. Bila daemon mati, CLI akan memberi pesan yang jelas. Perintah jurnal adalah pengecualian: jurnal tetap ditulis langsung ke SQLite bila daemon tidak terhubung.

## Jurnal

```bash
hariku note "menyelesaikan laporan bab dua"
hariku note "deploy berjalan lancar" --mood senang
hariku note "catatan kemarin" --day 2026-12-25
```

Mood bersifat bebas, misalnya senang, lelah, atau fokus. Jurnal tampil pada tile Jurnal di dashboard dan pada laporan bulanan.

## Menghapus data

```bash
hariku delete --day 2026-12-26
hariku delete --app brave-browser
```

- `--day` menghapus sesi fokus, sesi musik, interval sistem, dan jurnal pada satu hari.
- `--app` menghapus sesi fokus berdasarkan app_id dan sesi musik berdasarkan nama player yang sama persis. Nilai app_id harus sama persis seperti yang muncul pada laporan, misalnya `org.gnome.Terminal`.

Penghapusan bersifat permanen dan tidak punya trash. Pada dashboard, penghapusan hari hanya bisa lewat konfirmasi dua langkah pada tile Privasi dan Data.

## Membaca laporan

Laporan hari ini menampilkan total waktu aktif aplikasi, total laptop menyala, waktu idle, jam pertama dan terakhir aktif, aplikasi teratas beserta konteks judul terakhirnya, dan musik teratas hari itu lengkap dengan hitungan play, skip, dan replay.

Laporan bulanan menampilkan jumlah hari aktif, total waktu aktif, total musik didengar, aplikasi dan lagu terlaris, artis terlaris, dan semua jurnal dalam bulan itu.

Definisi musik yang dipakai laporan: skip adalah lagu yang ditinggalkan ke lagu lain sebelum selesai, completed adalah lagu yang didengar sampai selesai termasuk autoplay berikutnya, dan replay adalah pemutaran ulang lagu yang sama setelah selesai atau di-restart dari tengah lagu. Lihat `docs/ARCHITECTURE.md` untuk aturan lengkapnya.

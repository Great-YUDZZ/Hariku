# Troubleshooting Hariku

## `hariku today` selalu kosong

Penyebab paling umum adalah daemon belum jalan atau ekstensi GNOME belum aktif setelah login ulang. Periksa urutannya:

1. `hariku status` harus terhubung ke daemon, bukan jatuh ke fallback database. Bila tidak terhubung, jalankan `systemctl --user status hariku` dan baca lognya dengan `journalctl --user -u hariku -n 50`.
2. `gnome-extensions list --enabled` harus memuat `hariku-tracker@yudz.local`. Bila belum, logout dan login lagi setelah pemasangan, lalu cek lagi.
3. Pada dashboard, tile Sedang Berlangsung harus memperlihatkan aplikasi yang sedang difokuskan. Bila tile itu kosong terus padahal daemon terhubung, ekstensi Shell adalah penyebabnya.

## Musik tidak pernah tercatat

- Player harus mengekspos MPRIS. Untuk Brave, putar lagu di tab atau jendela PWA terlebih dahulu, lalu cek `hariku status` pada bagian now playing dan known players.
- Player berjenis agregator seperti playerctld sengaja dilewati karena ia bukan sumber lagu.
- Bila Brave memutar lagu tetapi tidak muncul sebagai player terbaca, beri tahu peramban lain atau VLC sebagai pembeda. Bila hanya Brave yang gagal, kemungkinan build Brave tersebut tidak mengekspos Media Session ke MPRIS pada konfigurasi itu, dan Hariku akan butuh jalur judul window sebagai fallback pada iterasi berikutnya.
- Sesi di bawah dua detik memang tidak disimpan. Lagu yang hanya dibuka sesaat tidak akan muncul di laporan, itu disengaja.

## Pause tidak mau berlanjut

Status pause disimpan di database, jadi daemon yang restart tetap dalam keadaan dijeda. Jalankan `hariku resume`. Bila perintah itu gagal karena daemon tidak terhubung, hidupkan daemon dulu lewat systemd atau manual.

## Judul aplikasi privat masih muncul di laporan lama

Daftar privat hanya memengaruhi segmen yang dibuka setelah aplikasi ditambahkan. Judul yang sudah tersimpan sebelum itu tetap ada sampai dihapus secara eksplisit:

```bash
hariku private add APP_ID
hariku delete --app APP_ID
```

## Dashboard gagal dibuka atau datanya kosong

- Pastikan daemon berjalan. Backend dashboard membaca laporan langsung dari SQLite, sehingga tile laporan tetap terisi walaupun daemon mati, tetapi tile Sedang Berlangsung dan tombol kontrol membutuhkan daemon.
- Error pada banner merah dashboard berasal dari backend Tauri. Baca pesannya, lalu cocokkan dengan `hariku status` di terminal.
- Bila menjalankan dari clone di partisi exFAT, `npm install` bisa gagal pada pembuatan symlink. Pindahkan clone dashboard ke filesystem Linux asli, atau build frontend dari salinan di filesystem yang mendukung symlink seperti dijelaskan di `docs/DASHBOARD.md`.

## Ekstensi tidak aktif setelah login ulang

Periksa tiga hal ini secara berurutan:

1. `gnome-extensions show hariku-tracker@yudz.local` untuk melihat status dan versi Shell yang didukung.
2. Log Shell lewat `journalctl /usr/bin/gnome-shell -b` dan cari nama ekstensi pada pesan error.
3. `metadata.json` saat ini hanya mendukung GNOME Shell 48. Pada GNOME versi lain ekstensi akan ditolak Shell sampai klaim versi tersebut diperbarui sesuai rilisnya.

## Memeriksa log daemon

```bash
journalctl --user -u hariku -f
```

Daemon systemd menulis log ringkas ke journald, termasuk sambungan ekstensi GNOME, event JSON yang tidak valid, dan kegagalan penyimpanan ke SQLite.

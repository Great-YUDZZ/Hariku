# Panduan Pengembang Hariku

Panduan ini menerangkan cara menjalankan Hariku dari source untuk pengembangan, pengujian, dan penerbitan rilis. Dokumentasi produk dan API yang lebih rinci ada di berkas lain dalam folder ini, terutama `ARCHITECTURE.md`, `API.md`, dan `DASHBOARD.md`.

## Prasyarat

| Alat | Dipakai untuk |
| --- | --- |
| Rust dan Cargo stabil | Membangun dan menjalankan daemon, CLI, dan backend Tauri. |
| Node.js 22 dan npm | Membangun dan mengembangkan frontend dashboard. |
| GNOME Shell 48 | Menjalankan ekstensi pelacak fokus di sesi Wayland atau X11. |
| Pustaka pengembangan Tauri v2 untuk Linux | Membangun dashboard desktop, misalnya paket webkit2gtk-4.1 dan GTK 3. |
| Player dengan MPRIS, misalnya Brave | Menguji pencatatan musik dari bus sesi. |

Khusus dashboard, menghindari masalah symlink `node_modules` di partisi exFAT: bila clone repo berada di filesystem yang tidak mendukung symlink, salin folder `dashboard` ke filesystem Linux asli seperti home pengguna untuk menjalankan `npm install` dan `npm run build`, lalu salin folder `dist` hasilnya kembali ke `dashboard/dist` bila backend Tauri akan dijalankan dari clone utama. Build daemon, ekstensi, dan script pemasangan tidak terkena masalah ini.

## Menjalankan daemon pengembangan

```bash
cargo run -- daemon
```

Di terminal lain, laporan dan kontrol bisa diuji dengan binary yang sama:

```bash
cargo run -- today
cargo run -- status
cargo run -- pause
cargo run -- resume
```

Path data mengikuti XDG secara default, yaitu database di `~/.local/share/hariku/hariku.db` dan soket di runtime dir sesi pengguna. Untuk pengujian terisolasi, environment variable `HARIKU_DB`, `HARIKU_EVENTS_SOCKET`, dan `HARIKU_CONTROL_SOCKET` bisa menunjuk ke file temp supaya tidak mengganggu data asli.

## Menjalankan frontend dan dashboard

Frontend web saja bisa dikembangkan dengan server Vite:

```bash
cd dashboard
npm install
npm run dev
```

Buka `http://localhost:1420` untuk melihat halaman React. Tanpa backend Tauri, panggilan invoke akan gagal dan halaman menampilkan banner error, tetapi layout, kalender, timeline, dan modal tetap bisa diperiksa secara visual.

Dashboard desktop lengkap dijalankan dengan:

```bash
cd dashboard
npm install
npm run tauri dev
```

Perintah itu menjalankan server pengembangan frontend dan jendela Tauri yang terhubung ke backend lokal. Untuk build frontend produksi saja gunakan `npm run build`, dan untuk pemeriksaan backend gunakan `cargo check` di folder `dashboard/src-tauri`.

## Memasang ekstensi versi pengembangan

Salin folder ekstensi ke folder ekstensi pengguna, aktifkan, lalu verifikasi daemon menerima event fokus:

```bash
cp -r gnome-extension/hariku_tracker ~/.local/share/gnome-shell/extensions/hariku-tracker@yudz.local
gnome-extensions enable hariku-tracker@yudz.local
./target/debug/hariku status
```

GNOME Shell yang sedang berjalan memakai cache modul JavaScript, jadi perubahan kode ekstensi baru termuat setelah logout dan login lagi. Tanpa langkah itu, data fokus bisa tetap kosong walaupun ekstensi berstatus aktif. Pencatatan proses aplikasi terbuka, musik MPRIS, dan jam laptop menyala tidak bergantung pada ekstensi dan tetap berjalan.

## Pengujian

```bash
cargo test
```

Di folder `dashboard`, build frontend diverifikasi dengan `npm run build`, dan backend Tauri diperiksa dengan `cargo check` di `dashboard/src-tauri`. Fake player MPRIS di `tests/fake_mpris_player.py` bisa dijalankan untuk menguji jalur musik secara lokal: player itu berpindah dari lagu uji pertama ke lagu uji kedua lalu pause, sehingga daemon harus mencatat lagu pertama sebagai skip dan lagu kedua sebagai sesi yang sedang berjalan. Detail hasil pengujian tiap langkah pembangunan dicatat di `TESTING.md`.

## Konvensi kode

Kode dibuat modular per tanggung jawab, bukan satu berkas raksasa. Komentar inline dijaga pendek, maksimal dua baris per blok, dan tanpa em dash. Setiap perubahan perilaku sebaiknya disertai unit test bila logikanya murni, dan pembaruan dokumentasi di folder `docs` bila kontrak atau tampilannya berubah.

## Proses rilis untuk maintainer

Rilis publik dibuat dari tag versi yang dipush ke GitHub. Nomor field versi internal di Cargo, Tauri, dan npm selalu memakai format tiga angka seperti 1.0.0, sedangkan nama tag dan judul rilis publik memakai bentuk pendek seperti `v1.0`.

1. Naikkan versi internal di `Cargo.toml`, `dashboard/package.json`, `dashboard/src-tauri/Cargo.toml`, dan `dashboard/src-tauri/tauri.conf.json` secara serentak.
2. Tulis catatan perubahan versi baru di `CHANGELOG.md`, jalankan `cargo test`, build frontend, dan pemeriksaan backend Tauri.
3. Commit perubahan versi dan changelog, lalu buat tag dengan `git tag v1.0` dan push tag dengan `git push origin v1.0`.
4. Workflow di `.github/workflows/release.yml` akan membangun daemon release, bundel Tauri `.deb` dan AppImage, tarball pemasangan lengkap lewat `scripts/package-release.sh`, dan file `SHA256SUMS`, lalu menerbitkan GitHub Release dari tag tersebut.
5. Periksa halaman release untuk memastikan semua aset terunggah, lalu perbarui README dan dokumentasi bila ada perubahan tampilan atau cara pemasangan.

## Arsitektur singkat untuk pengembang baru

Daemon adalah satu-satunya penulis database. Ia menerima event fokus dan idle dari ekstensi GNOME lewat soket event, sinyal lock dan sleep dari login1, polling MPRIS dan proses dari bus sesi dan `/proc`, lalu menulis sesi yang sudah selesai ke SQLite. Dashboard membaca database yang sama lewat library yang sama dengan CLI, dan mengirim pause, jurnal, serta penghapusan lewat soket kontrol. Membaca `ARCHITECTURE.md` dan `API.md` sebelum mengubah kontrak soket atau skema database sangat disarankan.

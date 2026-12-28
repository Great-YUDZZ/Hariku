# Pengujian Hariku

Dokumen ini mencatat pengujian yang benar-benar dijalankan untuk setiap langkah pembangunan, hasilnya, dan cara menjalankannya ulang. Status di bawah adalah hasil pada mesin pengembangan GNOME Shell 48.7 sesi Wayland dengan Brave dan Rust 1.99 serta Node 26.

## Matriks hasil

| Langkah | Pengujian | Hasil |
| --- | --- | --- |
| Fondasi tracker dan SQLite | `cargo test` 23 unit test: agregasi laporan, pause, daftar privat, hapus per hari dan aplikasi, fokus berpindah, idle, lock dan pause, tengah malam, tick membuka interval aktif, identitas lagu dengan trackid generik, lagu selesai natural, skip, restart menjadi replay, pause musik, dua player sekaligus, proses aplikasi terbuka, alias script wrapper, filter komponen sesi, resolusi ikon aplikasi, dan artUrl cover menjadi data URI | Lolos 23 dari 23 |
| Daemon dan CLI | Smoke test integrasi: daemon sungguhan dengan database temp, event fokus lewat soket, perintah pause, resume, private add, note, dan status lewat CLI, lalu isi SQLite diperiksa langsung. Event yang dikirim saat pause dipastikan tidak tercatat, dan judul aplikasi privat dipastikan tidak pernah tersimpan | Lolos semua pemeriksaan |
| Ekstensi GNOME | `node --check` pada extension.js, validasi JSON metadata, dan pemeriksaan kelima tipe event (hello, focus, title, idle, lock) cocok dengan protokol daemon | Lolos. Aktivasi di sesi Wayland sungguhan butuh logout dan login oleh pengguna, belum diverifikasi otomatis |
| MPRIS | Probe dengan fake player MPRIS sungguhan di session bus (`tests/fake_mpris_player.py`): lagu A playing lalu diganti di tengah, lalu lagu B. Status CLI saat berjalan dan baris `music_sessions` diperiksa. Pada langkah ini ditemukan dan diperbaiki bug parsing metadata, yaitu nilai metadata a{sv} terbungkus Variant yang perlu dibuka berlapis. Probe juga menemukan player Brave sungguhan yang sedang memutar lagu secara bersamaan, sehingga tracker diperbaiki menjadi satu lagu terbuka per player dan lagu Brave tersebut tercatat benar di samping fake player | Lolos semua pemeriksaan probe, termasuk skenario dua player sekaligus |
| Installer | Script install dan uninstall dijalankan di HOME sandbox dengan stub systemctl dan gnome-extensions: binary, unit systemd, dan folder ekstensi terpasang, service diaktifkan, uninstall menghapus binary tanpa menghapus data | Lolos |
| Dashboard frontend | `npm install` dan `npm run build` pada salinan folder di filesystem yang mendukung symlink | Lolos, build produksi terbentuk |
| Dashboard backend | `cargo check` pada crate Tauri, termasuk dependensi webkit2gtk | Lolos |
| Redesain Figma dan hapus card privasi | Link proto Figma tidak bisa dibuka alat (403 dari Figma dan timeout di browser), sehingga acuan dipakai dari render ekspor lokal Hariku Bento DS. Frontend dibuild ulang dengan token pastel DS, font Outfit dan Plus Jakarta Sans, efek hover expansion, dan logo empat kotak. Bundle hasil build diperiksa tidak lagi mengandung teks Privasi dan Data | Lolos build frontend |
| Layout vivid tanpa scroll dan modal detail | Di browser preview: tinggi dokumen sama dengan tinggi viewport, pola flex-grow terkonfirmasi 1.78, 1, 1, 1, 1, 1.78 sesuai gambar, transisi flex-grow 750ms aktif, tidak ada elemen scroll di dalam card, teks Privasi dan Data tidak ada, klik tunggal tidak membuka dialog, double-click tile Musik membuka dialog Detail Musik, dan Escape menutupnya. Pemeriksaan kalender dan section bawah: tidak ada input tanggal native, popover kalender berjudul bulan terpilih dan memilih hari mengganti tanggal terpilih, grid timeline berisi 365 sel untuk tahun berjalan, dan double-click timeline membuka Detail Timeline Aktivitas. Kotak timeline kemudian diperbesar dari 11px menjadi 15px dengan pitch 19px agar grid mengisi lebar card, tanpa mengubah cara label bulan diposisikan. Pemeriksaan lanjutan: tanggal panjang hanya muncul satu kali di card Hari Ini, pemilih bulan di header sudah tidak ada, dan modal Detail Hari Ini berisi daftar lengkap tanpa duplikasi statistik hero. Perombakan berikutnya: unit test parser folder Zed dan Antigravity serta agregasi proyek lolos, card Ringkasan, Proyek, dan Sedang Terbuka tampil dengan judul baru tanpa Jurnal, double-click tile proyek membuka Detail Proyek, dan status daemon live menyertakan open_apps termasuk brave-browser. Revisi timeline: di browser preview tidak ada input tanggal native, popover kalender berjudul Desember 2026 dan memilih hari mengganti tanggal terpilih, grid timeline berisi 365 sel, tooltip hover menampilkan tanggal dan keterangan aktivitas, menu dropdown tahun hanya berisi 2026 tanpa tahun masa depan, dan double-click timeline membuka Detail Timeline Aktivitas | Lolos |
| Dashboard layar kosong di dunia nyata | Frontend versi baru membaca field `opened_apps` dari backend lama yang belum punya field itu sehingga render crash dan hanya latar cream yang tampil. Perbaikan: pembacaan frontend dibuat aman dengan optional chaining, backend Tauri dibuild ulang sampai fieldnya terkonfirmasi ada di binary, lalu frontend dibuild ulang | Lolos build ulang backend dan frontend |
| Komentar dan dokumentasi | Pemeriksaan diff ekstraksi komentar: pemangkasan blok komentar menjadi maksimal dua baris dipastikan hanya menghapus baris komentar, lalu `cargo test` diulang | Lolos, 12 dari 12 tes tetap hijau |

## Menjalankan ulang

Unit test Rust:

```bash
cargo test
```

Smoke test daemon membutuhkan binary debug dan skrip Python yang tidak masuk repo (dibuat ad hoc saat pengembangan). Skenarionya bisa direplikasi manual dengan menetapkan `HARIKU_DB`, `HARIKU_EVENTS_SOCKET`, dan `HARIKU_CONTROL_SOCKET` ke path temp, menjalankan `hariku daemon`, mengirim JSON lines ke soket event, lalu memakai CLI normal.

Probe MPRIS:

```bash
python3 tests/fake_mpris_player.py &
hariku daemon   # dengan env HARIKU_* temp seperti di atas
hariku status   # harus menampilkan player fakehariku dan now playing
```

Fake player berpindah dari lagu A ke lagu B setelah enam detik, lalu pause pada detik kesebelas. Sesi lagu A harus berakhir sebagai skipped bila daemon dimatikan setelahnya.

Installer sandbox membutuhkan stub `systemctl` dan `gnome-extensions` pada PATH serta HOME temp, dengan binary debug yang disalin ke `target/release/hariku` lalu menjalankan `scripts/install.sh --no-build --no-start`.

Dashboard:

```bash
cd dashboard
npm install
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
```

## Batasan verifikasi yang disadari

- Musik dari PWA YouTube Music di Brave memakai jalur Media Session Chromium yang sama dengan player Brave sungguhan yang tercatat pada probe multi-player, tetapi sesi mendengarkan PWA itu sendiri oleh pengguna belum diabadikan sebagai fixture pengujian. Jalur MPRIS generik terverifikasi penuh lewat fake player, dan player Brave nyata terverifikasi tercatat berdampingan tanpa saling mengganggu.
- Ekstensi GNOME belum diuji dengan login ulang sungguhan oleh agen. Sintaks dan bentuk event terverifikasi, perilaku sinyal Shell di GNOME 48.7 perlu konfirmasi sekali dari pengguna setelah pemasangan.
- Tampilan dashboard belum difoto atau diperiksa visual oleh agen. Yang terverifikasi adalah build frontend produksi dan kompilasi backend Tauri. Pemeriksaan visual pertama sebaiknya dilakukan pengguna lewat `npm run tauri dev`.
- Pengujian pada filesystem exFAT untuk `npm install` memang gagal karena symlink, dan itu didokumentasikan sebagai batasan lingkungan, bukan kegagalan kode. Build frontend diverifikasi dari salinan di filesystem yang mendukung symlink.

# Arsitektur Hariku

Hariku terdiri dari empat komponen yang sengaja dipisah supaya daemon perekam tetap hidup walau dashboard ditutup, dan supaya bagian paling berisiko di Wayland bisa diuji sendiri.

## Komponen

| Komponen | Lokasi | Peran |
| --- | --- | --- |
| Daemon | `src/daemon.rs`, binary `hariku` | Pemilik tunggal tracker dan database. Menerima event ekstensi, sinyal login1, dan polling MPRIS, lalu menulis sesi ke SQLite. |
| Library inti | `src/lib.rs` lalu modul di `src/` | Dipakai bersama binary CLI dan dashboard Tauri. Berisi `db`, `tracker`, `config`, `protocol`, `bus`, `daemon`, `models`. |
| Ekstensi GNOME | `gnome-extension/hariku_tracker/` | Membaca fokus window, judul window, idle monitor, dan status lock dari GNOME Shell, lalu mengirim JSON lines lewat soket Unix. |
| Dashboard | `dashboard/` | Aplikasi Tauri bento. Membaca SQLite untuk laporan dan mengirim kontrol lewat soket kontrol daemon. |
| CLI | `src/main.rs` | Laporan hari ini dan bulanan langsung dari SQLite. Perintah kontrol lewat soket kontrol, dengan fallback tertentu untuk jurnal. |

## Kenapa ekstensi GNOME wajib ada

Wayland secara desain tidak mengizinkan aplikasi pengguna biasa melacak window aktif secara global. Karena itu Hariku memakai ekstensi GNOME Shell kecil yang berjalan di dalam proses Shell dan membaca sinyal `notify::focus-window`, `notify::title`, idle monitor Meta, serta `Main.sessionMode`. Ekstensi tidak merekam isi layar dan tidak merekam ketikan. Ia hanya mengirim nama aplikasi, judul window, status idle, dan status lock.

## Aliran data

1. Ekstensi GNOME mengirim event fokus, judul, idle, dan lock ke soket event di `$XDG_RUNTIME_DIR/hariku/events.sock`.
2. Daemon melakukan polling MPRIS tiap 2 detik ke semua nama bus `org.mpris.MediaPlayer2.*` selain `playerctld`.
3. Daemon juga mempolling `/proc` tiap 5 detik dan memetakan proses ke aplikasi lewat berkas desktop, untuk mencatat semua aplikasi yang terbuka termasuk yang berada di latar belakang. Pencatatan proses ini adalah pelengkap dan tidak bergantung pada ekstensi Shell, sehingga tetap bekerja sebelum login ulang mengaktifkan ekstensi.
4. Daemon mendengarkan sinyal login1 `PrepareForSleep` serta `Lock` dan `Unlock` pada sesi login sendiri.
5. Semua input masuk ke satu loop agregator yang diteruskan ke `FocusTracker`, `MusicTracker`, dan `ProcessTracker`.
6. Tracker menghasilkan segmen fokus, interval aktivitas, sesi musik, dan sesi proses yang sudah selesai.
7. Daemon menulis hasil tracker ke SQLite. Segmen terbuka di-checkpoint tiap 60 detik dengan menutup dan membuka segmen baru agar crash hanya kehilangan segmen yang sedang berjalan paling lama semenit.
8. CLI dan dashboard membaca SQLite. Pause, jurnal, daftar privat, dan penghapusan diubah lewat soket kontrol agar tracker daemon langsung ikut berubah.

## State machine fokus

`FocusTracker` di `src/tracker.rs` hanya mengenal event bertimestamp dan tidak menyentuh I/O, sehingga bisa diuji unit tanpa desktop sungguhan.

- Perpindahan fokus menutup segmen sebelumnya dan membuka segmen baru.
- Perubahan judul dalam aplikasi yang sama menutup segmen dan membuka segmen dengan konteks judul baru.
- Idle, lock, dan sleep menutup segmen aktif. Durasi saat ditinggal tidak terhitung sebagai waktu aplikasi, tetapi dicatat sebagai interval `idle`, `locked`, atau `asleep`.
- Saat user aktif lagi atau layar terbuka, segmen dibuka lagi untuk fokus terakhir yang diketahui.
- Pergantian tengah malam memecah segmen tepat di batas hari lokal.
- Pause menutup segmen dan interval apa pun, lalu mengabaikan event fokus sampai resume. Resume tidak membuka segmen secara otomatis, event fokus berikutnya yang membuka, agar atribusi selalu berasal dari Shell.

## State machine musik

`MusicTracker` menerima snapshot polling MPRIS: status putar, metadata, panjang lagu, dan posisi.

- Tracker menyimpan satu lagu terbuka per player, sehingga Brave dan player lain yang terlihat di bus pada saat yang sama tidak saling memfinalisasi. Pencocokan lagu memakai judul dan artis sebagai identitas utama, karena trackid yang diberikan Brave bersifat generik dan sama untuk semua lagu dalam satu sesi player.
- Tick daemon membuka interval aktivitas sejak daemon start walau ekstensi belum mengirim event. Akibatnya jam laptop menyala tetap tercatat dari start daemon, tetapi durasi fokus per aplikasi tetap membutuhkan ekstensi GNOME yang aktif. Status now playing memprioritaskan player yang sedang Playing dan terbaru.
- Waktu dengar diakumulasikan dari delta posisi selama status `Playing`. Lonjakan maju karena seek hanya dihitung sebesar waktu dinding. Posisi yang tidak berubah antar-poll (kasus properti Position beberapa player) dihitung sebesar waktu dinding.
- Berpindah ke lagu lain sebelum lagu mencapai akhir berarti `skipped`.
- Lagu yang mencapai kurang dari 3 detik dari akhir lalu berganti berarti `completed`, termasuk autoplay lagu berikutnya.
- Posisi meloncat dari tengah lagu ke lima detik pertama pada lagu yang sama berarti `restarted`, lalu sesi baru lagu yang sama dibuka dan ditandai replay saat disimpan.
- Player menghilang dari bus berarti `player_closed`.
- Pause perekaman dan shutdown daemon yang rapi berarti `interrupted`.
- Sesi dengan waktu dengar di bawah 2 detik tidak disimpan agar snapshot sesaat tidak menjadi noise, tetapi alasan akhir sesi selalu disimpan pada sesi yang lolos ambang itu.

Definisi skip dan replay disimpan sebagai alasan akhir dan flag pada sesi mentah, sehingga laporan bisa dihitung ulang bila definisi berubah tanpa melakukan perekaman ulang.

## Keputusan penting

- Satu database SQLite dan satu pemilik tulisan. Daemon adalah satu-satunya penulis sesi. CLI laporan dan dashboard membaca database yang sama lewat library yang sama.
- Dua soket Unix terpisah: soket event satu arah dari ekstensi, soket kontrol request dan response dari CLI dan dashboard. Keduanya dibuat dengan permission 0600 di runtime dir.
- Polling MPRIS 2 detik dipilih daripada mengejar semua sinyal PropertiesChanged, karena lebih toleran terhadap perbedaan implementasi player. Biayanya kecil untuk daemon yang sudah harus bangun tiap detik untuk tick.
- Sesi disimpan sebagai segmen kecil, bukan satu baris panjang. Ini membuat checkpoint, pergantian hari, idle, dan pause menjadi seragam: semuanya hanya menutup segmen yang terbuka.
- Pengaturan pause dan daftar aplikasi privat tinggal di tabel `settings`, bukan hanya di memori, supaya bertahan saat daemon restart dan bisa diubah konsisten dari CLI maupun dashboard.
- Dashboard tidak pernah menjadi syarat perekaman. Binary daemon yang sama juga menjadi CLI, jadi instalasi minimal hanya butuh satu binary dan satu unit systemd.

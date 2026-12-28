# Dashboard Hariku

Dashboard adalah aplikasi desktop Tauri v2 dengan frontend React 19, TypeScript, Vite, dan Tailwind CSS v4. Backend Tauri-nya memakai library hariku yang sama dengan daemon, jadi laporan dashboard tidak mungkin berbeda hitungannya dari CLI.

## Arah desain

Desainnya mengikuti desain Figma yang diberikan pengguna untuk Hariku, yang juga terekspor lokal sebagai Hariku Bento Design System. Link proto Figma sendiri tidak bisa dibuka alat otomatis (diblokir 403 dan timeout di browser), sehingga acuan visual yang dipakai adalah render ekspor lokal tersebut. Prinsipnya:

- Canvas cream terang dengan tile-tile pastel cerah per domain dan teks ink gelap. Warna menjadi penanda domain, bukan gradien dekoratif.
- Satu tile hero besar untuk total waktu aktif hari ini sebagai titik fokus, sisanya tile pendukung yang lebih kecil.
- Tidak ada timeline per jam dan tidak ada kategori produktif atau distraksi, sesuai scope produk yang diputuskan di awal.
- Mode terang adalah mode utama v1. Mode gelap belum dibuat.
- Logo aplikasi memakai gambar empat kotak bento warna (biru, oranye, hijau, kuning) yang diberikan pengguna. Gambar latar transparan itu dipotong persegi dari bounding box kotaknya, disimpan sebagai ikon Tauri 512x512, dan ditampilkan kecil di header dashboard.
- Setiap kartu memakai efek hover expansion dari DS: membesar halus `scale(1.032)` dan terangkat `-6px` dengan border pastel yang lebih tegas, kembali ke `scale(1)` saat tidak di-hover, dan dimatikan pada reduced-motion.
- Card Privasi dan Data sengaja dihilangkan dari dashboard atas permintaan pengguna. Fitur privat, pause, dan hapus data tetap ada di CLI dan backend, hanya tampilannya di dashboard yang dihapus.
- Layout desktop dibuat pas setinggi jendela tanpa perlu scroll halaman dan tanpa scroll di dalam card. Baris atas dan bawah berbagi tinggi viewport, dan card yang datanya banyak hanya menampilkan data secukupnya, maksimal dua baris ringkas.
- Card diperbesar dengan double-click untuk membuka satu card besar di tengah layar berisi informasi yang lebih lengkap dan jelas. Modal tertutup lewat tombol X, klik backdrop, atau tombol Escape. Klik tunggal tidak membuka apa pun.
- Semua durasi ditampilkan dalam jam dan menit saja tanpa detik, baik di dashboard maupun CLI.
- Tanggal hanya ditampilkan di satu tempat, yaitu judul card Hari Ini. Header hanya punya satu pemilih tanggal yang juga menentukan bulan pada card Bulan Ini, judul card lain tidak memuat tanggal atau bulan teks.
- Animasi hover melebar memakai transisi flex-grow 750ms, digabung dengan transisi transform dan bayangan kartu agar tidak saling menimpa.

## Palet warna token

| Token | Nilai | Dipakai untuk |
| --- | --- | --- |
| canvas | `#FBF7F0` | latar halaman |
| ink | `#171614` | teks utama dan tombol utama |
| tile hari ini | `#FFE382` | hero total aktif, inset `#FFF2C2`, bar `#C98D00` |
| tile berlangsung | `#FFFFFF` | fokus kini dan kontrol pause |
| tile musik | `#FFE2D9` | now playing dan lagu teratas, inset `#FFF2EE`, bar `#D4483B` |
| tile aplikasi | `#DCEBFF` | aplikasi teratas dan aplikasi terbuka, inset `#EEF5FF`, bar `#2A6BC4` |
| tile bulan ini | `#D7F2E2` | ringkasan bulanan, inset `#EDFAF2` |
| tile jurnal | `#FBE1F0` | catatan dan mood, inset `#FDF2F8`, chip mood `#BE3982` |

Teks selalu ink gelap di atas pastel, sehingga kontrasnya tetap terbaca. Batang durasi memakai warna vivid per tile, tetapi artefak visualnya hanya lebar batang, bukan satu-satunya pembawa informasi karena setiap baris tetap punya label teks dan angka durasi mono.

## Tipografi

- Outfit (variable, self-hosted lewat fontsource) untuk judul tile, angka besar, dan teks yang menonjol.
- Plus Jakarta Sans (variable, self-hosted) untuk teks isi dan seluruh UI.
- Space Mono (400 dan 700, self-hosted) khusus untuk durasi di ujung baris, chip dan label kecil, jam, dan tanggal, supaya lebar angka stabil dan tidak melompat saat berubah.
- Ikon adalah SVG dari lucide-react. Tidak ada emoji sebagai ikon.
- Semua target sentuh utama minimal setinggi 44px, dan animasi hover dimatikan pada `prefers-reduced-motion`.

## Peta tile

| Tile | Isi | Sumber data |
| --- | --- | --- |
| Hari Ini | tanggal panjang sebagai satu-satunya tampilan tanggal, daftar maksimal lima aplikasi yang dibuka hari ini masing-masing dengan ikon aplikasinya dan durasinya di kanan tanpa grafik | `get_day_summary` |
| Ringkasan | laptop menyala, rentang aktif, idle, total fokus, status merekam atau dijeda, tombol jeda dan lanjutkan | `get_day_summary`, `get_status`, dan `control` |
| Musik | now playing berisi cover, judul, dan artis saja, maksimal dua lagu teratas hari ini berisi cover, judul, artis, dan durasi saja tanpa player, hitungan, dan bar | `get_status` dan `get_day_summary` |
| Proyek Hari Ini | folder project dari judul window Zed, Antigravity, atau VS Code yang durasi fokusnya lebih dari satu jam, berisi nama folder, nama aplikasi, dan durasi | `get_day_summary` |
| Bulan Ini | total aktif, musik didengar, laptop menyala, hari aktif, lagu, artis, dan aplikasi terlaris | `get_month_summary` |
| Sedang Terbuka | aplikasi yang sedang terbuka sekarang beserta lamanya sudah terbuka, maksimal enam di card ringkas | `get_status` |

Satu pemilih tanggal ada di header dan bulan pada ringkasan mengikuti tanggal terpilih. Pemilih itu adalah kalender custom bertema aplikasi dengan popover putih, hari terpilih biru vivid, dan navigasi bulan, bukan input tanggal native sistem operasi.

Di bawah grid utama ada section yang bisa di-scroll berisi Timeline Aktivitas dengan grid hari setahun berwarna mengikuti intensitas hari itu, Streak Aktif dengan titik hari minggu berjalan, Progres Aplikasi yang menampilkan porsi durasi aplikasi terbuka bulan ini, dan Breakdown Aplikasi berupa radar lima aplikasi teratas bulan ini. Grid timeline memakai susunan menyatu gaya kontribusi: kolom adalah minggu dalam setahun, barisnya hari Senin sampai Minggu, label bulan berada di atas kolom minggu bulannya dimulai, dan legenda Sedikit ke Banyak berada di kanan bawah. Header timeline memakai dropdown tahun yang hanya berisi tahun yang sudah berjalan, hari di masa depan digambar redup dan tidak bisa diklik, dan hover pada kotak menampilkan tooltip bertema berisi tanggal dan jam aktif hari itu. Double-click pada timeline, progres, atau breakdown membuka modal detailnya. Dashboard memuat ulang datanya tiap lima belas detik secara senyap, tetapi perekaman tidak bergantung pada dashboard sama sekali. Menutup dashboard tidak menghentikan daemon. Double-click pada card membuka modal detailnya, sedangkan jurnal manual hanya tersedia lewat CLI `hariku note` dan tidak lagi ditampilkan sebagai card.

## Menjalankan dashboard

Prasyarat: Node.js dan npm, Rust, serta pustaka pengembangan Tauri v2 untuk Linux (webkit2gtk dan kawan-kawannya sesuai dokumentasi resmi Tauri).

```bash
cd dashboard
npm install
npm run tauri dev
```

Untuk build produksi frontend saja: `npm run build`. Untuk aplikasi desktop utuh: `npm run tauri build`, dengan catatan `bundle.active` saat ini false di `tauri.conf.json`, jadi hasil build berupa binary aplikasi tanpa installer paket.

### Khusus filesystem exFAT

Bila folder repo berada di partisi exFAT, `npm install` akan gagal membuat symlink di `node_modules/.bin` dengan error `EPERM`. Itu batasan filesystem, bukan bug kode. Pilihan praktisnya:

1. Clone repo kedua di filesystem Linux asli (home pengguna) hanya untuk menjalankan dashboard, atau
2. Pindahkan clone utama ke partisi Linux, atau
3. Build frontend dari salinan folder di filesystem yang mendukung symlink, lalu salin folder `dist` hasilnya kembali ke `dashboard/dist` untuk backend Tauri.

Daemon Rust dan ekstensi GNOME tidak punya masalah exFAT ini, pencarian target build Rust di exFAT hanya lebih lambat dan sesekali memberi peringatan hardlink yang tidak fatal.

## Command backend

Backend di `dashboard/src-tauri/src/main.rs` mengekspos empat command Tauri: `get_day_summary`, `get_month_summary`, `get_status`, dan `control`. Kontrak persisnya ada di `docs/API.md`. Bila daemon mati, `get_status` pada dashboard jatuh ke pembacaan SQLite langsung supaya tile tetap memberi informasi dasar.

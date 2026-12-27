# Dashboard Hariku

Dashboard adalah aplikasi desktop Tauri v2 dengan frontend React 19, TypeScript, Vite, dan Tailwind CSS v4. Backend Tauri-nya memakai library hariku yang sama dengan daemon, jadi laporan dashboard tidak mungkin berbeda hitungannya dari CLI.

## Arah desain

Desainnya bento cerah yang dibuat baru khusus Hariku, bukan memakai design system yang sudah ada. Prinsipnya:

- Canvas cream terang dengan tile-tile pastel cerah per domain dan teks ink gelap. Warna menjadi penanda domain, bukan gradien dekoratif.
- Satu tile hero besar untuk total waktu aktif hari ini sebagai titik fokus, sisanya tile pendukung yang lebih kecil.
- Tidak ada timeline per jam dan tidak ada kategori produktif atau distraksi, sesuai scope produk yang diputuskan di awal.
- Mode terang adalah mode utama v1. Mode gelap belum dibuat.
- Logo aplikasi memakai gambar empat kotak bento warna (biru, oranye, hijau, kuning) yang diberikan pengguna. Gambar latar transparan itu dipotong persegi dari bounding box kotaknya, disimpan sebagai ikon Tauri 512x512, dan ditampilkan kecil di header dashboard.

## Palet warna token

| Token | Nilai | Dipakai untuk |
| --- | --- | --- |
| canvas | `#FFF7ED` | latar halaman |
| ink | `#1D1D1F` | teks utama dan tombol utama |
| tile hari ini | `#FFD66B` | hero total aktif, aksen amber |
| tile berlangsung | `#FFFFFF` | fokus kini dan kontrol pause |
| tile musik | `#FFE0D6` | now playing dan lagu teratas, aksen coral `#FF5A4E` |
| tile aplikasi | `#DBEAFE` | aplikasi teratas, aksen biru `#2563EB` |
| tile bulan ini | `#D9F7E8` | ringkasan bulanan |
| tile jurnal | `#FFE3F1` | catatan dan mood, chip mood `#FF8FB5` |
| tile privasi | `#E9E4FF` | daftar privat, player terbaca, hapus data |

Teks selalu ink gelap di atas pastel, sehingga kontrasnya tetap terbaca. Batang durasi memakai warna vivid per tile, tetapi artefak visualnya hanya lebar batang, bukan satu-satunya pembawa informasi karena setiap baris tetap punya label teks dan angka durasi mono.

## Tipografi

- Space Grotesk (variable, self-hosted lewat fontsource) untuk judul dan seluruh teks UI.
- Space Mono (400 dan 700, self-hosted) khusus untuk durasi, jam, tanggal, dan angka hitung, supaya lebar angka stabil dan tidak melompat saat berubah.
- Ikon adalah SVG dari lucide-react. Tidak ada emoji sebagai ikon.
- Semua target sentuh utama minimal setinggi 44px, dan animasi hover dimatikan pada `prefers-reduced-motion`.

## Peta tile

| Tile | Isi | Sumber data |
| --- | --- | --- |
| Hari Ini | total aktif besar, rentang jam aktif, laptop menyala, idle, jumlah segmen | `get_day_summary` |
| Sedang Berlangsung | aplikasi dan judul fokus kini, status merekam atau dijeda, tombol jeda dan lanjutkan | `get_status` dan `control` |
| Musik | now playing, lagu teratas hari ini dengan plays, skip, replay | `get_status` dan `get_day_summary` |
| Aplikasi Teratas Hari Ini | batang durasi per aplikasi dan contoh konteks judul | `get_day_summary` |
| Bulan Ini | total aktif, musik didengar, laptop menyala, hari aktif, lagu, artis, dan aplikasi terlaris | `get_month_summary` |
| Jurnal Hari Ini | daftar jurnal hari terpilih dan formulir tambah jurnal | `get_day_summary` dan `control.note_add` |
| Privasi dan Data | daftar aplikasi privat, player MPRIS terbaca, hapus data satu hari dengan konfirmasi | `get_status` dan `control.delete_day` |

Pemilih tanggal dan bulan ada di header. Dashboard memuat ulang datanya tiap lima belas detik secara senyap, tetapi perekaman tidak bergantung pada dashboard sama sekali. Menutup dashboard tidak menghentikan daemon.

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

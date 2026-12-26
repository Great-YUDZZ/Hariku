# ERD dan Skema Database Hariku

Database Hariku adalah satu berkas SQLite lokal, secara default di `~/.local/share/hariku/hariku.db`. Versi skema dikelola dengan `PRAGMA user_version` dan saat ini versi 2. Versi 1 membuat lima tabel awal, versi 2 menambah tabel `app_sessions` untuk pencatatan aplikasi terbuka berdasarkan proses. Pembuatan tabel terjadi otomatis saat database pertama dibuka oleh daemon, CLI, atau dashboard.

## Diagram relasi

Tabel-tabel di Hariku sengaja tidak memakai foreign key. Hubungannya bersifat temporal lewat kolom `day` dan timestamp, bukan relasi kepemilikan antar baris. Diagram di bawah menunjukkan entity dan atribusi yang memang tersimpan.

```mermaid
erDiagram
    focus_sessions {
        INTEGER id PK "baris segmen fokus"
        TEXT app_id "wm_class atau app id GNOME"
        TEXT window_title "judul window, NULL bila privat"
        INTEGER started_at "unix detik"
        INTEGER ended_at "unix detik"
        TEXT day "YYYY-MM-DD lokal"
    }
    music_sessions {
        INTEGER id PK "baris sesi satu lagu"
        TEXT player "suffix nama bus MPRIS"
        TEXT track_id "mpris:trackid, boleh kosong"
        TEXT title "xesam:title"
        TEXT artist "xesam:artist digabung koma"
        TEXT album "xesam:album"
        INTEGER length_us "mpris:length mikrosekon"
        INTEGER started_at "unix detik"
        INTEGER ended_at "unix detik"
        INTEGER played_seconds "detik benar-benar diputar"
        TEXT end_reason "completed/skipped/restarted/player_closed/interrupted"
        INTEGER is_replay "0 atau 1"
        TEXT day "YYYY-MM-DD lokal"
    }
    activity_intervals {
        INTEGER id PK "baris interval keadaan sistem"
        TEXT kind "active/idle/locked/asleep"
        INTEGER started_at "unix detik"
        INTEGER ended_at "unix detik"
        TEXT day "YYYY-MM-DD lokal"
    }
    app_sessions {
        INTEGER id PK "baris aplikasi terbuka per proses"
        TEXT app_id "app id dari berkas desktop"
        INTEGER started_at "unix detik"
        INTEGER ended_at "unix detik"
        TEXT day "YYYY-MM-DD lokal"
    }
    notes {
        INTEGER id PK "baris jurnal"
        TEXT day "YYYY-MM-DD lokal"
        TEXT mood "mood opsional, boleh NULL"
        TEXT body "isi catatan"
        INTEGER created_at "unix detik"
    }
    settings {
        TEXT key PK "kunci pengaturan"
        TEXT value "nilai teks, JSON untuk private_apps"
    }

    notes }o--|| focus_sessions : "berbagi hari yang sama (day)"
    music_sessions }o--|| activity_intervals : "berbagi hari yang sama (day)"
```

## Definisi tabel

### `focus_sessions`

Satu baris adalah satu segmen fokus berkesinambungan, bukan satu sesi aplikasi seharian. Segmen ditutup saat fokus berpindah, judul berubah, user idle, layar terkunci, sistem sleep, perekaman dijeda, tengah malam, atau checkpoint berkala.

- `app_id`: wm_class window dari GNOME, contohnya `code`, `brave-browser`, atau `org.gnome.Terminal`. Fallback ke app id tracker GNOME lalu `unknown`.
- `window_title`: judul window pada awal segmen. `NULL` untuk aplikasi privat, karena judulnya dibuang sebelum disimpan.
- Durasi segmen selalu dihitung sebagai `ended_at - started_at` pada query laporan. Tidak ada kolom durasi terpisah supaya tidak ada dua sumber kebenaran.
- Indeks: `day`, lalu `app_id`.

### `music_sessions`

Satu baris adalah satu kali pemutaran sebuah lagu dari sebuah player hingga berakhir dengan satu alasan.

- `player`: suffix nama bus MPRIS setelah `org.mpris.MediaPlayer2.`, contohnya nama instance Brave atau fake player pengujian.
- `track_id`: nilai `mpris:trackid` bila player menyediakannya, selain itu string kosong.
- `played_seconds`: total detik yang benar-benar berada dalam status playing, diakumulasikan dari delta posisi. Ini bukan selisih `ended_at - started_at` karena lagu bisa dijeda di tengah.
- `end_reason`: salah satu dari `completed`, `skipped`, `restarted`, `player_closed`, `interrupted`.
- `is_replay`: 1 bila sesi ini adalah pemutaran ulang lagu yang sama setelah sesi sebelumnya untuk lagu yang sama berakhir `completed` atau `restarted`.
- Indeks: `day`, lalu gabungan `title` dan `artist`.

### `app_sessions` (sejak skema versi 2)

Satu baris adalah satu rentang sebuah aplikasi sedang terbuka sebagai proses, termasuk aplikasi yang berada di latar belakang dan tidak sedang difokuskan.

- `app_id`: identitas aplikasi dari berkas desktop, mengutamakan `StartupWMClass` bila tersedia lalu nama berkas desktop. Contohnya `brave-browser` dan `code`. Bila banyak entri desktop memakai binary yang sama, seperti Brave dan PWA nya, pemetaan memakai entri pertama agar nama aplikasi stabil. Ini sumber data daftar "Aplikasi yang dibuka" pada CLI dan dashboard.
- Durasi terbuka adalah gabungan rentang per app_id, bukan jumlah umur semua proses helpernya. Tracker menyimpan satu rentang terbuka per aplikasi dari saat proses pertamanya terlihat sampai proses terakhirnya hilang.
- Rentang dihitung dari pertama kali terlihat oleh polling `/proc`, bukan dari waktu luncur proses yang sebenarnya sebelum daemon jalan.
- Indeks: `day`, lalu `app_id`.

### `activity_intervals`

Satu baris adalah satu rentang keadaan sistem yang berkesinambungan.

- `kind`: `active` saat user aktif, `idle` setelah idle monitor GNOME melewati ambang 5 menit, `locked` saat layar terkunci, dan `asleep` saat sistem dalam suspend.
- Total jam laptop menyala untuk satu hari adalah jumlah semua interval hari itu. Jam pertama aktif adalah `MIN(started_at)` interval `active`, dan jam terakhir aktif adalah `MAX(ended_at)` interval `active`.
- Indeks: `day`.

### `notes`

Satu baris adalah satu catatan jurnal manual milik satu hari. Jurnal tidak memakai foreign key ke sesi fokus karena catatan tetap valid walaupun tidak ada segmen fokus yang tercatat pada hari itu.

- Indeks: `day`.

### `settings`

Tabel kunci nilai untuk pengaturan yang harus bertahan saat daemon restart.

| Key | Isi | Nilai default |
| --- | --- | --- |
| `paused` | Status pause perekaman sebagai `1` atau `0`. | tidak ada, dibaca sebagai false |
| `private_apps` | Array JSON berisi app_id privat, contohnya `["keepassxc"]`. | tidak ada, dibaca sebagai array kosong |

## Semantik kolom `day` dan waktu

- Semua timestamp adalah Unix epoch detik dalam INTEGER. Tampilan jam selalu dikonversi ke zona waktu lokal saat dibaca.
- Kolom `day` adalah tanggal lokal `YYYY-MM-DD` dari waktu mulai baris tersebut. Segmen yang melewati tengah malam dipecah tracker tepat di batas hari, jadi satu baris tidak pernah menembus dua hari.
- Query bulanan memakai awalan `YYYY-MM` pada kolom `day`, misalnya `substr(day, 1, 7) = '2026-12'`.
- Laporan harian menjumlahkan segmen dan interval berdasarkan kolom `day`, bukan berdasarkan rentang timestamp mentah. Ini yang membuat pergantian hari yang rapi di tracker menjadi penting.

## Penghapusan data

- `delete_by_day` menghapus baris pada `focus_sessions`, `music_sessions`, `activity_intervals`, `app_sessions`, dan `notes` untuk satu nilai `day`.
- `delete_by_app` menghapus `focus_sessions` dan `app_sessions` berdasarkan `app_id` yang sama persis, serta `music_sessions` berdasarkan `player` yang sama persis. Interval sistem dan jurnal tidak disentuh oleh penghapusan per aplikasi.
- Penghapusan lewat soket kontrol juga membuang segmen yang sedang terbuka pada cakupan penghapusan agar bagian yang baru saja dihapus tidak muncul lagi dari segmen yang belum disimpan. Bagian sesudah penghapusan tetap tercatat normal.

# API Hariku

Hariku tidak membuka port jaringan. API-nya adalah dua soket Unix lokal JSON-lines (satu objek JSON per baris, diakhiri newline), command CLI yang memakainya, dan command Tauri pada dashboard. Semua kontrak di halaman ini adalah versi protokol v1.

## Transport

| Soket | Path default | Arah | Permission |
| --- | --- | --- | --- |
| Event | `$XDG_RUNTIME_DIR/hariku/events.sock` | ekstensi GNOME menulis, daemon membaca | 0600 |
| Kontrol | `$XDG_RUNTIME_DIR/hariku/control.sock` | CLI dan dashboard mengirim perintah, daemon menjawab satu baris JSON | 0600 |

Path soket dan database bisa ditimpa untuk pengujian lewat environment variable `HARIKU_DB`, `HARIKU_EVENTS_SOCKET`, dan `HARIKU_CONTROL_SOCKET`. Lihat `src/config.rs`.

Aturan umum kedua soket:

- Encoding UTF-8, satu pesan JSON per baris.
- Baris kosong diabaikan.
- Field `at` pada event bersifat opsional. Bila pengirim tidak mengisinya, daemon memakai waktu terima event sebagai timestamp.
- Kegagalan mem-parse satu baris hanya membuat baris itu dicatat ke log daemon, koneksi tidak diputus karenanya.

## Soket event: ekstensi GNOME ke daemon

Soket ini satu arah. Daemon tidak pernah menulis jawaban ke soket event.

Salam pembuka yang dikirim ekstensi segera setelah tersambung:

```json
{"type": "hello", "version": "0.1.0"}
```

### Event `focus`

Dikirim saat window fokus berpindah aplikasi.

| Field | Tipe | Wajib | Keterangan |
| --- | --- | --- | --- |
| `type` | string | ya | Selalu `"focus"`. |
| `app_id` | string | ya | wm_class window, fallback app id GNOME, terakhir `"unknown"`. |
| `title` | string atau null | tidak | Judul window. String kosong atau aplikasi privat diperlakukan daemon sebagai tanpa judul. |
| `at` | integer | tidak | Unix detik dari pengirim, biasanya kosong. |

```json
{"type": "focus", "app_id": "code", "title": "main.rs - hariku - Visual Studio Code"}
```

### Event `title`

Dikirim saat judul window yang sedang difokuskan berubah dalam aplikasi yang sama, misalnya tab browser berpindah atau file editor berganti.

```json
{"type": "title", "app_id": "brave-browser", "title": "YouTube Music"}
```

### Event `idle`

Dikirim idle monitor GNOME saat ambang idle terlampaui dan saat user aktif lagi.

```json
{"type": "idle", "idle": true}
```

```json
{"type": "idle", "idle": false}
```

### Event `lock`

Dikirim saat status terkunci layar berubah menurut GNOME Shell. Daemon juga mendengarkan sinyal login1 sebagai jalur kedua, dan tracker menoleransi event ganda karena perubahan status yang sama adalah no-op.

```json
{"type": "lock", "locked": true}
```

## Soket kontrol: CLI dan dashboard ke daemon

Setiap perintah dibalas tepat satu baris JSON:

```json
{"ok": true, "message": "pong"}
```

Bentuk gagalnya selalu memakai `ok: false` dan pesan yang bisa ditampilkan apa adanya ke pengguna:

```json
{"ok": false, "message": "perintah tidak valid: ..."}
```

### Daftar perintah

| Command | Field tambahan | Isi data pada jawaban sukses |
| --- | --- | --- |
| `ping` | tidak ada | tidak ada, pesan `pong` |
| `status` | tidak ada | objek status, lihat di bawah |
| `pause` | tidak ada | tidak ada, perekaman dijeda dan segmen terbuka ditutup |
| `resume` | tidak ada | tidak ada, perekaman dilanjutkan |
| `private_list` | tidak ada | array app_id privat |
| `private_add` | `app_id` string | array app_id privat terbaru |
| `private_remove` | `app_id` string | array app_id privat terbaru |
| `delete_day` | `day` string `YYYY-MM-DD` | jumlah baris terhapus per tabel |
| `delete_app` | `app_id` string | jumlah baris terhapus per tabel |
| `note_add` | `day` string opsional, `mood` string atau null opsional, `body` string wajib | tidak ada |

Contoh perintah:

```json
{"command": "pause"}
```

```json
{"command": "private_add", "app_id": "keepassxc"}
```

```json
{"command": "note_add", "day": "2026-12-26", "mood": "senang", "body": "selesai refactor dashboard"}
```

Contoh jawaban `delete_day`:

```json
{"ok": true, "message": "data hari 2026-12-26 dihapus", "data": {"focus": 42, "music": 7, "activity": 51, "notes": 1}}
```

### Isi data `status`

```json
{
  "ok": true,
  "message": "status",
  "data": {
    "paused": false,
    "private_apps": ["keepassxc"],
    "current_focus": ["code", "main.rs - hariku"],
    "now_playing": {"player": "brave", "title": "Sebuah Lagu", "artist": "Artisnya"},
    "known_players": ["brave"]
  }
}
```

- `current_focus` adalah tuple `[app_id, judul]` atau null. Judul sudah difilter untuk aplikasi privat.
- `now_playing` adalah lagu yang sedang tercatat tracker musik, atau null.
- `known_players` adalah suffix nama bus MPRIS yang terlihat pada polling terakhir.

Catatan privasi penting: menjadikan aplikasi privat hanya berlaku untuk segmen yang dibuka setelahnya. Judul yang sudah terlanjur tersimpan sebelum aplikasi masuk daftar privat tidak dihapus otomatis. Hapus judul lama dengan `delete_app` bila diperlukan.

## Pemetaan CLI

Binary `hariku` memakai soket kontrol untuk semua perintah perubahan, dan membaca SQLite langsung untuk laporan.

| Perintah CLI | Diteruskan ke | Fallback bila daemon mati |
| --- | --- | --- |
| `hariku daemon` | menjalankan daemon itu sendiri | tidak berlaku |
| `hariku today [--json]` | SQLite langsung | tidak berlaku |
| `hariku month [YYYY-MM] [--json]` | SQLite langsung | tidak berlaku |
| `hariku status [--json]` | soket kontrol `status` | membaca paused, daftar privat, dan fokus terakhir langsung dari SQLite |
| `hariku pause` | soket kontrol `pause` | gagal dengan pesan daemon belum jalan |
| `hariku resume` | soket kontrol `resume` | gagal dengan pesan daemon belum jalan |
| `hariku private list/add/remove` | soket kontrol `private_*` | gagal dengan pesan daemon belum jalan |
| `hariku delete --day/--app` | soket kontrol `delete_*` | gagal dengan pesan daemon belum jalan |
| `hariku note "..." [--mood x] [--day YYYY-MM-DD]` | soket kontrol `note_add` | menulis langsung ke SQLite supaya jurnal tidak hilang saat daemon mati |

Tepat satu dari `--day` dan `--app` wajib diberikan pada `hariku delete`. Tanpa subcommand, binary menjalankan daemon, bentuk yang dipakai unit systemd.

## Command Tauri dashboard

Frontend memanggil backend Tauri lewat `invoke`. Backend membaca SQLite lewat library hariku yang sama dan meneruskan kontrol ke soket kontrol daemon.

| Invoke name | Argumen | Balasan |
| --- | --- | --- |
| `get_day_summary` | `day` string `YYYY-MM-DD` | `DaySummary`, sama seperti `hariku today --json` |
| `get_month_summary` | `month` string `YYYY-MM` | `MonthSummary`, sama seperti `hariku month --json` |
| `get_status` | tidak ada | objek status soket kontrol, atau fallback langsung dari SQLite bila daemon tidak terhubung |
| `control` | `command` objek perintah soket kontrol | `ControlResponse` apa adanya dari daemon |

Struktur JSON `DaySummary` dan `MonthSummary` mengikuti struct laporan di `src/db.rs`. Field yang paling sering dipakai frontend: `active_seconds`, `laptop_on_seconds`, `first_active_at`, `last_active_at`, `top_apps` berisi `app_id`, `seconds`, `segments`, `example_title`, `opened_apps` berisi `app_id`, `seconds`, `sessions` untuk semua aplikasi yang terbukti terbuka sebagai proses termasuk di latar belakang, dan `top_tracks` berisi `title`, `artist`, `played_seconds`, `plays`, `skips`, `completions`, `replays`.

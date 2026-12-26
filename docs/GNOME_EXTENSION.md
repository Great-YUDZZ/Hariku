# Ekstensi GNOME Shell Hariku

Ekstensi di `gnome-extension/hariku_tracker/` adalah pendamping wajib daemon di sesi Wayland. Tanpa ekstensi ini, daemon tidak punya sumber data fokus window yang sah menurut desain Wayland. Di sesi X11 ekstensi yang sama tetap dipakai supaya perilaku tidak bercabang.

## Halaman yang dibaca ekstensi

Extensi hanya membaca empat sinyal dari dalam GNOME Shell:

1. `global.display` sinyal `notify::focus-window` untuk perpindahan fokus.
2. Sinyal `notify::title` pada window yang sedang difokuskan untuk perubahan judul, misalnya ganti tab atau ganti file.
3. `Meta.IdleMonitor.get_core()` dengan `add_idle_watch` pada lima menit dan `add_user_active_watch` untuk status idle.
4. `Main.sessionMode` sinyal `locked-changed` untuk status kunci layar.

Nama aplikasi diambil dari `window.get_wm_class()`. Bila kosong, ekstensi memakai app id dari `Shell.WindowTracker` berdasarkan PID window, dan terakhir fallback ke string `unknown`.

## Protokol keluar

Setiap perubahan dikirim sebagai satu baris JSON ke soket event daemon, persis seperti skema di `docs/API.md`: `hello`, `focus`, `title`, `idle`, dan `lock`.

Koneksi soket memakai `Gio.SocketClient` ke Unix socket di runtime dir pengguna. Bila daemon belum naik atau koneksi putus di tengah jalan, ekstensi mencoba menyambung ulang tiap lima detik dan mengirim ulang event fokus serta lock terkini begitu tersambung, sehingga daemon tidak menggantung pada keadaan basi.

## Yang sengaja tidak dilakukan ekstensi

- Tidak membaca isi layar, screenshot, atau clipboard.
- Tidak merekam ketikan. Idle monitor hanya memberi tahu bahwa input berhenti atau mulai lagi, tanpa isi input apa pun.
- Tidak mengirim semua judul semua window. Hanya window yang sedang difokuskan yang dilacak judulnya.
- Tidak menyimpan data sendiri. Semua penyimpanan ada di daemon dan SQLite.

## Pemasangan dan aktivasi

Script installer menyalin folder ini ke `~/.local/share/gnome-shell/extensions/hariku-tracker@yudz.local` dan menjalankan `gnome-extensions enable`. Di Wayland, Shell yang sedang berjalan umumnya tidak memuat ekstensi yang baru dipasang sampai pengguna logout dan login lagi. Sampai itu terjadi, daemon akan tetap mencatat musik dari MPRIS dan sinyal login1, tetapi tidak akan menerima event fokus aplikasi dan idle dari Shell.

Pemeriksaan cepat setelah login ulang:

```bash
gnome-extensions list --enabled
hariku status
```

Nama `hariku-tracker@yudz.local` harus muncul pada daftar, dan berpindah aplikasi lalu menjalankan `hariku today` setelah beberapa detik harus memperlihatkan segmen aplikasi yang baru.

## Kompatibilitas versi

`metadata.json` saat ini hanya menyatakan dukungan untuk GNOME Shell 48, karena API yang dipakai (ESM GJS, `Main.sessionMode`, idle monitor) berubah antar rilis besar Shell. Setelah upgrade GNOME besar, cek log daemon lewat `journalctl --user -u hariku -f` dan baris `ekstensi GNOME tersambung` dari event hello. Bila ekstensi tidak muncul sama sekali, penyebab paling umum adalah klaim `shell-version` pada metadata belum mencakup versi Shell yang baru.

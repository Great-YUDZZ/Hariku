# Pemasangan Hariku

Prasyarat: Linux dengan GNOME Shell 48, Rust (untuk build dari sumber), Node.js dan npm hanya bila ingin menjalankan dashboard. Brave atau player MPRIS lain hanya dibutuhkan bila ingin mencatat musik.

## Pemasangan otomatis

Dari root repo:

```bash
./scripts/install.sh
```

Script ini melakukan empat hal:

1. Build daemon Rust versi release.
2. Memasang binary ke `~/.local/bin/hariku`.
3. Memasang unit systemd user ke `~/.config/systemd/user/hariku.service`, melakukan `daemon-reload`, lalu `enable --now` supaya daemon autostart sejak login berikutnya dan langsung jalan sekarang.
4. Menyalin ekstensi ke `~/.local/share/gnome-shell/extensions/hariku-tracker@yudz.local` dan mengaktifkannya bila bisa.

Opsi script: `--no-build` memakai binary release yang sudah ada, `--no-start` hanya mengaktifkan service untuk login berikutnya tanpa menyalakannya sekarang.

Setelah pemasangan, logout dan login lagi satu kali. Ini kebutuhan umum GNOME di Wayland: ekstensi Shell baru tidak bisa dimuat penuh ke sesi yang sedang berjalan. Lalu verifikasi:

```bash
hariku status
hariku today
```

## Pemasangan manual

```bash
cargo build --release
install -m 0755 target/release/hariku ~/.local/bin/hariku
install -m 0644 systemd/hariku.service ~/.config/systemd/user/hariku.service
cp -r gnome-extension/hariku_tracker ~/.local/share/gnome-shell/extensions/hariku-tracker@yudz.local
systemctl --user daemon-reload
systemctl --user enable --now hariku.service
gnome-extensions enable hariku-tracker@yudz.local
```

## File yang dibuat saat runtime

| Path | Fungsi |
| --- | --- |
| `~/.local/share/hariku/hariku.db` | Database SQLite seluruh data Hariku. |
| `~/.config/hariku/config.toml` | Konfigurasi opsional daemon. Dibuat manual oleh pengguna bila diperlukan. |
| `$XDG_RUNTIME_DIR/hariku/events.sock` | Soket event dari ekstensi GNOME, permission 0600. |
| `$XDG_RUNTIME_DIR/hariku/control.sock` | Soket kontrol CLI dan dashboard, permission 0600. |

Contoh `config.toml`:

```toml
[daemon]
idle_threshold_minutes = 5
mpris_poll_seconds = 2
checkpoint_seconds = 60
```

Catatan: ambang idle di config harus selaras dengan konstanta lima menit di `extension.js`, karena idle monitor hidup di dalam GNOME Shell.

## Pencopotan

```bash
./scripts/uninstall.sh
```

Script ini menghentikan dan menonaktifkan service, menghapus binary, unit systemd, dan folder ekstensi. Data lokal di `~/.local/share/hariku` tetap disimpan. Tambahkan `--purge-data` hanya bila data Hariku juga ingin dihapus permanen.

## Catatan filesystem exFAT untuk dashboard

Repo yang di-clone di partisi exFAT tidak bisa dipakai langsung untuk `npm install`, karena exFAT tidak mendukung symlink pada `node_modules/.bin`. Gejalanya berupa error `EPERM` saat npm membuat symlink. Solusinya adalah menjalankan `npm install` dan build frontend di salinan folder pada filesystem ext4 atau btrfs (misalnya clone kedua di home), atau memindahkan seluruh clone Hariku ke partisi Linux. Daemon Rust dan ekstensi GNOME tidak terkena masalah ini. Detailnya ada di `docs/DASHBOARD.md`.

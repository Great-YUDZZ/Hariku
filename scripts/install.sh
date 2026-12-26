#!/usr/bin/env bash
# Memasang Hariku: binary daemon, unit systemd user, ekstensi GNOME.
# Opsi: --no-build pakai binary existing, --no-start tidak menyalakan service.
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD=1
START=1

for arg in "$@"; do
    case "$arg" in
        --no-build) BUILD=0 ;;
        --no-start) START=0 ;;
        -h|--help)
            echo "Pakai: scripts/install.sh [--no-build] [--no-start]"
            exit 0
            ;;
        *)
            echo "Opsi tidak dikenal: $arg" >&2
            exit 2
            ;;
    esac
done

BIN_SRC="$REPO_DIR/target/release/hariku"
if [ "$BUILD" -eq 1 ]; then
    echo "Membangun daemon release..."
    cargo build --release --manifest-path "$REPO_DIR/Cargo.toml"
fi
if [ ! -x "$BIN_SRC" ]; then
    echo "Binary tidak ditemukan di $BIN_SRC, jalankan tanpa --no-build." >&2
    exit 1
fi

BIN_DIR="${XDG_BIN_HOME:-$HOME/.local/bin}"
SYSTEMD_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
EXT_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/gnome-shell/extensions"
mkdir -p "$BIN_DIR" "$SYSTEMD_DIR" "$EXT_DIR"

install -m 0755 "$BIN_SRC" "$BIN_DIR/hariku"
install -m 0644 "$REPO_DIR/systemd/hariku.service" "$SYSTEMD_DIR/hariku.service"

EXT_SRC="$REPO_DIR/gnome-extension/hariku_tracker"
EXT_DST="$EXT_DIR/hariku-tracker@yudz.local"
rm -rf "$EXT_DST"
cp -r "$EXT_SRC" "$EXT_DST"

echo "Daemon terpasang di $BIN_DIR/hariku"
echo "Unit systemd terpasang di $SYSTEMD_DIR/hariku.service"
echo "Ekstensi GNOME terpasang di $EXT_DST"

if command -v systemctl >/dev/null 2>&1; then
    systemctl --user daemon-reload
    if [ "$START" -eq 1 ]; then
        systemctl --user enable --now hariku.service
        echo "Service hariku dicoba dinyalakan."
    else
        systemctl --user enable hariku.service
        echo "Service hariku diaktifkan untuk login berikutnya (mode --no-start)."
    fi
fi

if command -v gnome-extensions >/dev/null 2>&1; then
    # Di Wayland ekstensi baru aktif penuh setelah logout dan login lagi.
    gnome-extensions enable hariku-tracker@yudz.local 2>/dev/null \
        || echo "Catatan: aktifkan ekstensi setelah logout/login (khas Wayland)."
fi

echo "Selesai. Cek dengan: hariku status"

#!/usr/bin/env bash
# Mencopot Hariku. Data tidak dihapus kecuali --purge-data diberikan.
set -euo pipefail

PURGE=0
for arg in "$@"; do
    case "$arg" in
        --purge-data) PURGE=1 ;;
        -h|--help)
            echo "Pakai: scripts/uninstall.sh [--purge-data]"
            exit 0
            ;;
        *)
            echo "Opsi tidak dikenal: $arg" >&2
            exit 2
            ;;
    esac
done

BIN_DIR="${XDG_BIN_HOME:-$HOME/.local/bin}"
CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"
DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"

if command -v systemctl >/dev/null 2>&1; then
    systemctl --user disable --now hariku.service 2>/dev/null || true
    rm -f "$CONFIG_HOME/systemd/user/hariku.service"
    systemctl --user daemon-reload 2>/dev/null || true
fi

if command -v gnome-extensions >/dev/null 2>&1; then
    gnome-extensions disable hariku-tracker@yudz.local 2>/dev/null || true
fi

rm -f "$BIN_DIR/hariku"
rm -rf "$DATA_HOME/gnome-shell/extensions/hariku-tracker@yudz.local"

if [ "$PURGE" -eq 1 ]; then
    rm -rf "$DATA_HOME/hariku" "$CONFIG_HOME/hariku"
    echo "Data lokal Hariku ikut dihapus."
else
    echo "Data lokal tetap disimpan di $DATA_HOME/hariku"
fi

echo "Hariku dicopot."

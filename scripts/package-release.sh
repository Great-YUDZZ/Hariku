#!/usr/bin/env bash
# Mengemas tarball rilis Hariku dari binary yang sudah dibangun.
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION_INPUT="${1:-1.0}"
VERSION="${VERSION_INPUT#v}"
ARCH="${ARCH:-x86_64}"
DAEMON_BIN="${DAEMON_BIN:-$REPO_DIR/target/release/hariku}"
DASH_BIN="${DASH_BIN:-$REPO_DIR/dashboard/src-tauri/target/release/hariku-dashboard}"
OUT_DIR="${OUT_DIR:-$REPO_DIR/dist-release}"
STAGE_NAME="hariku-v${VERSION}-linux-${ARCH}"
STAGE="$OUT_DIR/$STAGE_NAME"

if [ ! -x "$DAEMON_BIN" ]; then
    echo "Binary daemon tidak ditemukan: $DAEMON_BIN" >&2
    exit 1
fi
if [ ! -x "$DASH_BIN" ]; then
    echo "Binary dashboard tidak ditemukan: $DASH_BIN" >&2
    exit 1
fi

rm -rf "$STAGE"
mkdir -p "$STAGE/bin" "$STAGE/gnome-extension" "$STAGE/systemd" "$STAGE/scripts" "$STAGE/icons"
cp "$DAEMON_BIN" "$STAGE/bin/hariku"
cp "$DASH_BIN" "$STAGE/bin/hariku-dashboard"
cp -r "$REPO_DIR/gnome-extension/hariku_tracker" "$STAGE/gnome-extension/"
cp "$REPO_DIR/systemd/hariku.service" "$STAGE/systemd/"
cp "$REPO_DIR/scripts/install.sh" "$REPO_DIR/scripts/uninstall.sh" "$STAGE/scripts/"
chmod 755 "$STAGE"/scripts/*.sh
cp "$REPO_DIR/LICENSE" "$REPO_DIR/README.md" "$STAGE/"
cp "$REPO_DIR/dashboard/src-tauri/icons/icon.png" "$STAGE/icons/hariku-dashboard.png"

cat > "$STAGE/hariku-dashboard.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Hariku
Comment=Pencatat aktivitas komputer lokal untuk Linux GNOME
Exec=hariku-dashboard
Icon=hariku-dashboard
Categories=Utility;
Terminal=false
EOF

tar -czf "$OUT_DIR/${STAGE_NAME}.tar.gz" -C "$OUT_DIR" "$STAGE_NAME"
echo "Tarball dibuat: $OUT_DIR/${STAGE_NAME}.tar.gz"

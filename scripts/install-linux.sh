#!/usr/bin/env bash
# Install or reinstall the app binary + desktop entry.
# Never writes to the notes data directory (~/.local/share/kanaban-notes).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "==> Building release binary…"
cargo build --release

BIN_DIR="${XDG_BIN_HOME:-$HOME/.local/bin}"
SHARE_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
APP_DIR="$SHARE_DIR/applications"
ICON_DIR="$SHARE_DIR/icons/hicolor/256x256/apps"
DATA_DIR="$SHARE_DIR/kanaban-notes"

mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_DIR"

install -m 755 "$ROOT/target/release/kanaban-notes" "$BIN_DIR/kanaban-notes"

# Rewrite desktop entry each install so re-runs stay correct
cat > "$APP_DIR/kanaban-notes.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Kanaban Notes
Comment=Lightweight floating sticky-note kanban
Exec=$BIN_DIR/kanaban-notes
Icon=kanaban-notes
Terminal=false
Categories=Office;Utility;
StartupNotify=false
X-GNOME-UsesNotifications=false
EOF

if [[ -f "$ROOT/packaging/kanaban-notes.png" ]]; then
  install -m 644 "$ROOT/packaging/kanaban-notes.png" "$ICON_DIR/kanaban-notes.png"
fi

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$APP_DIR" 2>/dev/null || true
fi

echo
echo "Installed binary : $BIN_DIR/kanaban-notes"
echo "Desktop entry    : $APP_DIR/kanaban-notes.desktop"
echo "Notes data (safe): $DATA_DIR/state.json"
echo
echo "Ensure $BIN_DIR is on your PATH, then run: kanaban-notes"
echo "Updating later will replace only the binary — notes are never deleted by this script."

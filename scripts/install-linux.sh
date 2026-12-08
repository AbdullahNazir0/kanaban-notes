#!/usr/bin/env bash
# Install or reinstall the app binary + desktop entry + icons.
# Never writes to the notes data directory (~/.local/share/kanaban-notes).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "==> Building release binary…"
cargo build --release

BIN_DIR="${XDG_BIN_HOME:-$HOME/.local/bin}"
SHARE_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
APP_DIR="$SHARE_DIR/applications"
ICON_BASE="$SHARE_DIR/icons/hicolor"
DATA_DIR="$SHARE_DIR/kanaban-notes"

mkdir -p "$BIN_DIR" "$APP_DIR"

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

# Install icon into hicolor theme (dock / app grid)
for size in 16 24 32 48 64 128 256 512; do
  src="$ROOT/packaging/kanaban-notes-${size}.png"
  if [[ ! -f "$src" ]]; then
    src="$ROOT/packaging/kanaban-notes.png"
  fi
  if [[ -f "$src" ]]; then
    dest_dir="$ICON_BASE/${size}x${size}/apps"
    mkdir -p "$dest_dir"
    install -m 644 "$src" "$dest_dir/kanaban-notes.png"
  fi
done

# Also place a scalable/fallback copy
if [[ -f "$ROOT/packaging/kanaban-notes.png" ]]; then
  mkdir -p "$ICON_BASE/256x256/apps"
  install -m 644 "$ROOT/packaging/kanaban-notes.png" "$ICON_BASE/256x256/apps/kanaban-notes.png"
fi

if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "$ICON_BASE" 2>/dev/null || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$APP_DIR" 2>/dev/null || true
fi

echo
echo "Installed binary : $BIN_DIR/kanaban-notes"
echo "Desktop entry    : $APP_DIR/kanaban-notes.desktop"
echo "Icons            : $ICON_BASE/*/apps/kanaban-notes.png"
echo "Notes data (safe): $DATA_DIR/state.json"
echo
echo "Ensure $BIN_DIR is on your PATH, then run: kanaban-notes"
echo "Updating later will replace only the binary/icons — notes are never deleted by this script."

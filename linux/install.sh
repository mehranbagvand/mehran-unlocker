#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
INSTALL_DIR="$HOME/.local/share/mehran-unlocker"
BIN_DIR="$HOME/.local/bin"
DESKTOP_DIR="$HOME/.local/share/applications"
ICON_DIR="$HOME/.local/share/icons/hicolor/256x256/apps"

mkdir -p "$INSTALL_DIR/core" "$BIN_DIR" "$DESKTOP_DIR" "$ICON_DIR"

BIN_SRC="$ROOT_DIR/target/release/mehran_unlocker"
if [[ ! -f "$BIN_SRC" ]]; then
  echo "Building release binary..."
  (cd "$ROOT_DIR" && cargo build --release)
fi

cp -f --remove-destination "$BIN_SRC" "$INSTALL_DIR/mehran_unlocker"
chmod +x "$INSTALL_DIR/mehran_unlocker"

cp -a --remove-destination "$ROOT_DIR/upstream/vpn-core/core/"* "$INSTALL_DIR/core/"
chmod +x "$INSTALL_DIR/core/"*

if [[ -d "$ROOT_DIR/upstream/vpn-core/assets/flags" ]]; then
  mkdir -p "$INSTALL_DIR/assets/flags"
  cp -a "$ROOT_DIR/upstream/vpn-core/assets/flags/"* "$INSTALL_DIR/assets/flags/"
fi

if [[ -f "$ROOT_DIR/assets/icon.png" ]]; then
  cp -f "$ROOT_DIR/assets/icon.png" "$INSTALL_DIR/icon.png"
  cp -f "$ROOT_DIR/assets/icon.png" "$ICON_DIR/mehran-unlocker.png"
elif [[ -f "$ROOT_DIR/upstream/unlocker/linux/icon.png" ]]; then
  cp -f "$ROOT_DIR/upstream/unlocker/linux/icon.png" "$INSTALL_DIR/icon.png"
  cp -f "$ROOT_DIR/upstream/unlocker/linux/icon.png" "$ICON_DIR/mehran-unlocker.png"
fi

ln -sf "$INSTALL_DIR/mehran_unlocker" "$BIN_DIR/mehran-unlocker"

sed "s|__INSTALL_DIR__|$INSTALL_DIR|g" "$ROOT_DIR/linux/mehran-unlocker.desktop" > "$DESKTOP_DIR/mehran-unlocker.desktop"
chmod +x "$DESKTOP_DIR/mehran-unlocker.desktop"

if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "$HOME/.local/share/icons/hicolor" >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$DESKTOP_DIR" >/dev/null 2>&1 || true
fi

echo "Installed Mehran Unlocker to $INSTALL_DIR"

#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
INSTALL_DIR="$HOME/.local/share/mehran-unlocker"
BIN_DIR="$HOME/.local/bin"
DESKTOP_DIR="$HOME/.local/share/applications"

mkdir -p "$INSTALL_DIR/core" "$BIN_DIR" "$DESKTOP_DIR"

BIN_SRC="$ROOT_DIR/target/release/mehran_unlocker"
if [[ ! -f "$BIN_SRC" ]]; then
  echo "Building release binary..."
  (cd "$ROOT_DIR" && cargo build --release)
fi

cp -f "$BIN_SRC" "$INSTALL_DIR/mehran_unlocker"
chmod +x "$INSTALL_DIR/mehran_unlocker"

cp -a "$ROOT_DIR/upstream/vpn-core/core/"* "$INSTALL_DIR/core/"
chmod +x "$INSTALL_DIR/core/"*

if [[ -d "$ROOT_DIR/upstream/vpn-core/assets/flags" ]]; then
  mkdir -p "$INSTALL_DIR/assets/flags"
  cp -a "$ROOT_DIR/upstream/vpn-core/assets/flags/"* "$INSTALL_DIR/assets/flags/"
fi

if [[ -f "$ROOT_DIR/assets/icon.png" ]]; then
  cp -f "$ROOT_DIR/assets/icon.png" "$INSTALL_DIR/icon.png"
elif [[ -f "$ROOT_DIR/upstream/unlocker/linux/icon.png" ]]; then
  cp -f "$ROOT_DIR/upstream/unlocker/linux/icon.png" "$INSTALL_DIR/icon.png"
fi

ln -sf "$INSTALL_DIR/mehran_unlocker" "$BIN_DIR/mehran-unlocker"

sed "s|__INSTALL_DIR__|$INSTALL_DIR|g" "$ROOT_DIR/linux/mehran-unlocker.desktop" > "$DESKTOP_DIR/mehran-unlocker.desktop"
chmod +x "$DESKTOP_DIR/mehran-unlocker.desktop"

echo "Installed Mehran Unlocker to $INSTALL_DIR"

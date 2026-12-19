#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
UNLOCKER_SRC="${1:-$HOME/Downloads/Antigravity}"
VPN_SRC="${2:-$HOME/Downloads/arman-vpn}"

if [[ -d "$UNLOCKER_SRC" ]]; then
  echo "Syncing unlocker upstream from $UNLOCKER_SRC ..."
  rsync -a --delete \
    --exclude='.git' \
    --exclude='target' \
    --exclude='.devpilot' \
    --exclude='src/lib.rs' \
    "$UNLOCKER_SRC/" "$ROOT_DIR/upstream/unlocker/"
fi

if [[ -d "$VPN_SRC/core" ]]; then
  echo "Syncing VPN core upstream from $VPN_SRC ..."
  mkdir -p "$ROOT_DIR/upstream/vpn-core/core" "$ROOT_DIR/upstream/vpn-core/assets"
  rsync -a --delete "$VPN_SRC/core/" "$ROOT_DIR/upstream/vpn-core/core/"
  if [[ -d "$VPN_SRC/data/flutter_assets/assets/flags" ]]; then
    rsync -a --delete "$VPN_SRC/data/flutter_assets/assets/flags/" "$ROOT_DIR/upstream/vpn-core/assets/flags/"
  fi
  if [[ -f "$VPN_SRC/LICENSE" ]]; then
    cp -a "$VPN_SRC/LICENSE" "$ROOT_DIR/upstream/vpn-core/LICENSE"
  fi
fi

echo "Done. Review changes with: git -C $ROOT_DIR status"

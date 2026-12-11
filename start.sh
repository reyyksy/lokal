#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

BIN_DIR="./target/release"
SERVER_BIN="$BIN_DIR/lokal-server"
MANAGE_BIN="$BIN_DIR/manage-account"

# Auto-compile jika binary belum ada
if [ ! -x "$SERVER_BIN" ]; then
  if ! command -v cargo >/dev/null 2>&1; then
    echo ""
    echo "  [X] Rust / Cargo belum terpasang di sistem ini."
    echo "      Install Rust terlebih dahulu dengan:"
    echo "      curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    echo ""
    exit 1
  fi

  echo ""
  echo "  [*] Mengompilasi LAN File Explorer (mode release)..."
  echo "      Proses ini hanya berjalan sekali saat pertama kali dijalankan."
  echo ""
  cargo build --release
fi

mkdir -p ./shared

echo ""
echo "  ▶  Menjalankan LAN Web File Explorer (Rust Engine)..."
echo "  ℹ  Tekan Ctrl+C untuk menghentikan server."
echo ""
exec "$SERVER_BIN" "$@"

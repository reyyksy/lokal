#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

BIN_DIR="./target/release"
SERVER_BIN="$BIN_DIR/lokal-server"
MANAGE_BIN="$BIN_DIR/manage-account"

# Auto-compile jika binary belum ada
if [ ! -x "$SERVER_BIN" ] || [ ! -x "$MANAGE_BIN" ]; then
  if ! command -v cargo >/dev/null 2>&1; then
    echo ""
    echo "  [X] Rust / Cargo belum terpasang di sistem ini."
    echo "      Install Rust terlebih dahulu dengan:"
    echo "      curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    echo ""
    exit 1
  fi

  echo ""
  echo "  [*] Mengompilasi LAN File Explorer & CLI Manajemen (mode release)..."
  echo "      Proses ini hanya berjalan sekali saat pertama kali dijalankan."
  echo ""
  cargo build --release
fi

mkdir -p ./shared

# Jika user memberikan argumen CLI langsung (mis. ./manage.sh list, ./manage.sh add user pass)
if [ $# -gt 0 ]; then
  exec "$MANAGE_BIN" "$@"
fi

# Menu manajemen lengkap (launcher server, akun, hak akses, traffic log, build)
while true; do
  echo ""
  echo "  ╔══════════════════════════════════════════════════════╗"
  echo "  ║     LAN FILE EXPLORER (Rust Edition) — Management    ║"
  echo "  ╚══════════════════════════════════════════════════════╝"
  echo ""
  echo "  Pilih mode:"
  echo ""
  echo "  1) Jalankan Server (port ${PORT:-3000})"
  echo "  2) Kelola Akun, Hak Akses & Traffic Log"
  echo "  3) Build Ulang Binary (cargo build --release)"
  echo "  4) Keluar"
  echo ""
  read -rp "  Pilihan [1-4]: " pilihan

  case "$pilihan" in
    1)
      echo ""
      echo "  ▶  Menjalankan LAN File Server di port ${PORT:-3000} ..."
      echo "  ℹ  Tekan Ctrl+C untuk menghentikan server."
      echo ""
      "$SERVER_BIN"
      ;;
    2)
      echo ""
      "$MANAGE_BIN"
      ;;
    3)
      echo ""
      cargo build --release
      echo "  ✔  Build selesai."
      ;;
    4|"")
      echo ""
      echo "  Keluar."
      echo ""
      exit 0
      ;;
    *)
      echo ""
      echo "  [!] Pilihan tidak valid."
      ;;
  esac
done

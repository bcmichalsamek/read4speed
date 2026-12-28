#!/usr/bin/env bash
# Build and package read4speed locally or via GitHub Actions.
# Usage:
#   ./scripts/build.sh setup                     # install rust targets, check linkers
#   ./scripts/build.sh local [all|win64|linux-amd64|rpi64]
#   ./scripts/build.sh gh   [all|win64|linux-amd64|rpi64]

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

MODE="${1:-local}"
TARGET="${2:-all}"

win64_triple="x86_64-pc-windows-gnu"
win64_linker="x86_64-w64-mingw32-gcc"
win64_bin="read4speed.exe"

linux_amd64_triple="x86_64-unknown-linux-gnu"
linux_amd64_linker="x86_64-linux-gnu-gcc"
linux_amd64_bin="read4speed"

rpi64_triple="aarch64-unknown-linux-gnu"
rpi64_linker="aarch64-linux-gnu-gcc"
rpi64_bin="read4speed"

check_linker() {
  local linker="$1"
  if [ -n "$linker" ] && ! command -v "$linker" >/dev/null 2>&1; then
    echo "Missing linker: $linker" >&2
    echo "Install it with: sudo apt-get install -y mingw-w64 gcc-aarch64-linux-gnu gcc-x86-64-linux-gnu" >&2
    exit 1
  fi
}

setup() {
  rustup target add "$win64_triple" "$linux_amd64_triple" "$rpi64_triple"
  check_linker "$win64_linker"
  check_linker "$rpi64_linker"
  echo "Toolchains ready."
}

build_one() {
  local name="$1" triple="$2" linker="$3" bin="$4"
  check_linker "$linker"

  if [ -n "$linker" ]; then
    local env_name="CARGO_TARGET_$(echo "$triple" | tr '[:lower:]-' '[:upper:]_')_LINKER"
    export "$env_name=$linker"
  fi

  cargo build --release --locked --target "$triple"

  local stage="dist/read4speed-$name"
  rm -rf "$stage"
  mkdir -p dist "$stage"
  cp "target/$triple/release/$bin" "$stage/"
  cp README.md "$stage/"

  if [ "$name" = "win64" ]; then
    rm -f "dist/read4speed-$name.zip"
    (cd dist && zip -q -r "read4speed-$name.zip" "read4speed-$name")
    echo "dist/read4speed-$name.zip"
  else
    rm -f "dist/read4speed-$name.tar.gz"
    tar -czf "dist/read4speed-$name.tar.gz" -C dist "read4speed-$name"
    echo "dist/read4speed-$name.tar.gz"
  fi
}

build_local() {
  case "$TARGET" in
    all)         build_one win64 "$win64_triple" "$win64_linker" "$win64_bin"
                 build_one linux-amd64 "$linux_amd64_triple" "$linux_amd64_linker" "$linux_amd64_bin"
                 build_one rpi64 "$rpi64_triple" "$rpi64_linker" "$rpi64_bin" ;;
    win64)       build_one win64 "$win64_triple" "$win64_linker" "$win64_bin" ;;
    linux-amd64) build_one linux-amd64 "$linux_amd64_triple" "$linux_amd64_linker" "$linux_amd64_bin" ;;
    rpi64)       build_one rpi64 "$rpi64_triple" "$rpi64_linker" "$rpi64_bin" ;;
    *) echo "Unknown target: $TARGET" >&2; exit 1 ;;
  esac
}

build_gh() {
  if ! command -v gh >/dev/null 2>&1; then
    echo "gh CLI is required (sudo apt-get install -y gh)" >&2
    exit 1
  fi
  if [ "$TARGET" = "all" ]; then
    gh workflow run release.yml
  else
    gh workflow run release.yml -f target="$TARGET"
  fi
  gh run list --workflow=release.yml --limit 1
}

case "$MODE" in
  setup) setup ;;
  local) build_local ;;
  gh)    build_gh ;;
  *) echo "Usage: $0 [setup|local|gh] [all|win64|linux-amd64|rpi64]" >&2; exit 1 ;;
esac

#!/usr/bin/env bash
set -euo pipefail

# Build a universal macOS binary (x86_64 + aarch64) and produce a zip in dist/

ROOT_DIR=$(cd "$(dirname "$0")/.." && pwd)
DIST_DIR="$ROOT_DIR/dist"
BIN_NAME="codesync"

mkdir -p "$DIST_DIR"

echo "Adding targets..."
rustup target add x86_64-apple-darwin aarch64-apple-darwin

echo "Building x86_64..."
cargo build --release --target x86_64-apple-darwin

echo "Building aarch64..."
cargo build --release --target aarch64-apple-darwin

X86_BIN="$ROOT_DIR/target/x86_64-apple-darwin/release/$BIN_NAME"
ARM_BIN="$ROOT_DIR/target/aarch64-apple-darwin/release/$BIN_NAME"
UNIVERSAL_BIN="$DIST_DIR/$BIN_NAME-universal"

if [[ ! -f "$X86_BIN" ]]; then
  echo "x86_64 binary not found: $X86_BIN" >&2
  exit 1
fi

if [[ ! -f "$ARM_BIN" ]]; then
  echo "aarch64 binary not found: $ARM_BIN" >&2
  exit 1
fi

echo "Creating universal binary with lipo..."
lipo -create "$X86_BIN" "$ARM_BIN" -output "$UNIVERSAL_BIN"
chmod +x "$UNIVERSAL_BIN"

ZIP_PATH="$DIST_DIR/$BIN_NAME-macos-universal.zip"
echo "Packing $ZIP_PATH"
cd "$DIST_DIR"
rm -f "$ZIP_PATH"
zip -q "$ZIP_PATH" "$(basename "$UNIVERSAL_BIN")"

echo "Done. Output: $ZIP_PATH"

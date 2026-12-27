#!/bin/sh
# Sable one-line installer for Linux x86_64/ARM64 and macOS Apple Silicon.
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/Edipcm-hash/sable/main/install.sh | sh
#   SABLE_VERSION=v2.1.0 SABLE_INSTALL_DIR="$HOME/bin" sh install.sh
# Downloads the matching GitHub release ZIP, verifies it against SHA256SUMS,
# and installs the `sable` binary. Temporary files are removed on exit.
set -eu

REPO="${SABLE_REPO:-Edipcm-hash/sable}"
INSTALL_DIR="${SABLE_INSTALL_DIR:-$HOME/.local/bin}"
TAG="${SABLE_VERSION:-}"
TMPDIR_SABLE="$(mktemp -d 2>/dev/null || mktemp -d -t sable-install)"
trap 'rm -rf "$TMPDIR_SABLE"' EXIT INT TERM

say() { printf '%s\n' "$*"; }
die() { printf 'sable installer: %s\n' "$*" >&2; exit 1; }

command -v curl >/dev/null 2>&1 || command -v wget >/dev/null 2>&1 || die "curl or wget is required"
command -v unzip >/dev/null 2>&1 || die "unzip is required"

if [ -z "$TAG" ]; then
  TAG="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" 2>/dev/null | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n 1 || true)"
fi
[ -n "$TAG" ] || die "could not determine the latest release; set SABLE_VERSION=vX.Y.Z"

os="$(uname -s 2>/dev/null || true)"
arch="$(uname -m 2>/dev/null || true)"
case "$os:$arch" in
  Linux:x86_64|Linux:amd64) target="linux-x86_64-gnu" ;;
  Linux:aarch64|Linux:arm64) target="linux-aarch64-gnu" ;;
  Darwin:arm64) target="macos-native" ;;
  Darwin:x86_64) die "macOS Intel binaries are not published yet (macOS asset is Apple Silicon); use cargo install --git https://github.com/$REPO --locked --bin sable" ;;
  *) die "unsupported platform $os/$arch; use cargo install --git https://github.com/$REPO --locked --bin sable" ;;
esac

asset="sable-${TAG}-${target}.zip"
base="https://github.com/$REPO/releases/download/$TAG"
say "Sable $TAG ($target) → $INSTALL_DIR/sable"

fetch() {
  if command -v curl >/dev/null 2>&1; then curl -fsSL "$1" -o "$2"; else wget -q "$1" -O "$2"; fi
}
fetch "$base/$asset" "$TMPDIR_SABLE/$asset" || die "download failed: $base/$asset"
fetch "$base/SHA256SUMS" "$TMPDIR_SABLE/SHA256SUMS" || die "could not download SHA256SUMS"

line="$(grep "  ${asset}\$" "$TMPDIR_SABLE/SHA256SUMS" | head -n 1 || true)"
[ -n "$line" ] || die "no checksum entry for $asset"
if command -v sha256sum >/dev/null 2>&1; then
  (cd "$TMPDIR_SABLE" && printf '%s\n' "$line" | sha256sum -c - >/dev/null) || die "checksum mismatch for $asset"
elif command -v shasum >/dev/null 2>&1; then
  (cd "$TMPDIR_SABLE" && printf '%s\n' "$line" | shasum -a 256 -c - >/dev/null) || die "checksum mismatch for $asset"
else
  die "sha256sum/shasum not found; cannot verify the download"
fi

unzip -q "$TMPDIR_SABLE/$asset" -d "$TMPDIR_SABLE/unpacked" || die "unzip failed"
[ -f "$TMPDIR_SABLE/unpacked/sable" ] || die "release ZIP did not contain sable"
mkdir -p "$INSTALL_DIR"
cp "$TMPDIR_SABLE/unpacked/sable" "$INSTALL_DIR/sable"
chmod 0755 "$INSTALL_DIR/sable"
say "Installed: $INSTALL_DIR/sable"
say "Version:   $("$INSTALL_DIR/sable" --version)"
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) say "Add this directory to PATH: export PATH=\"$INSTALL_DIR:\$PATH\"" ;;
esac
say "Note: the macOS binary is not code-signed; Gatekeeper may ask you to allow it."

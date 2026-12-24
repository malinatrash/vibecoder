#!/usr/bin/env bash
# Builds a .deb, an AppImage and a plain archive in target/bundle.
# Needs `cargo install --locked cargo-packager`.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
bundle="target/bundle"
name="$bundle/Vibecoder-$version-linux-$(uname -m)"

mkdir -p "$bundle"
cargo build --release --locked
# The program is stripped already, and the bundled strip chokes on newer libraries.
APPIMAGE_EXTRACT_AND_RUN=1 NO_STRIP=1 cargo packager --release --verbose --formats deb,appimage --out-dir target/packager
mv target/packager/*.deb "$name.deb"
mv target/packager/*.AppImage "$name.AppImage"
tar -czf "$name.tar.gz" -C target/release vibecoder -C "$PWD" README.md LICENSE
ls "$bundle"

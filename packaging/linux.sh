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
# cargo-packager would fetch this launcher itself, but with rights appimagetool no longer accepts.
launcher="${XDG_CACHE_HOME:-$HOME/.cache}/.cargo-packager/AppImage/AppRun-$(uname -m)"
curl -fsSL --create-dirs -o "$launcher" "https://github.com/tauri-apps/binary-releases/releases/download/apprun-old/$(basename "$launcher")"
chmod 755 "$launcher"
APPIMAGE_EXTRACT_AND_RUN=1 cargo packager --release --formats deb,appimage --out-dir target/packager
mv target/packager/*.deb "$name.deb"
mv target/packager/*.AppImage "$name.AppImage"
tar -czf "$name.tar.gz" -C target/release vibecoder -C "$PWD" README.md LICENSE
ls "$bundle"

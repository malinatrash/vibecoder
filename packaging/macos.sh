#!/usr/bin/env bash
# Builds Vibecoder.app, a disk image and a zip in target/bundle.
# Without arguments for this Mac only; `packaging/macos.sh universal` runs on Apple silicon and Intel.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
export MACOSX_DEPLOYMENT_TARGET=12.0
bundle="target/bundle"
app="$bundle/Vibecoder.app"

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
if [[ "${1:-}" == universal ]]; then
  arch=universal
  for target in aarch64-apple-darwin x86_64-apple-darwin; do
    cargo build --release --locked --target "$target"
  done
  lipo -create -output "$app/Contents/MacOS/vibecoder" target/{aarch64,x86_64}-apple-darwin/release/vibecoder
else
  arch="$(uname -m)"
  cargo build --release --locked
  cp target/release/vibecoder "$app/Contents/MacOS/vibecoder"
fi
cp assets/icon.icns "$app/Contents/Resources/icon.icns"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Vibecoder</string>
  <key>CFBundleDisplayName</key><string>Vibecoder</string>
  <key>CFBundleIdentifier</key><string>com.malinatrash.vibecoder</string>
  <key>CFBundleExecutable</key><string>vibecoder</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.developer-tools</string>
  <key>LSMinimumSystemVersion</key><string>$MACOSX_DEPLOYMENT_TARGET</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
codesign --force --sign - "$app"

name="$bundle/Vibecoder-$version-macos-$arch"
ditto -c -k --keepParent "$app" "$name.zip"
staging="$(mktemp -d)"
trap 'rm -rf "$staging"' EXIT
ditto "$app" "$staging/Vibecoder.app"
ln -s /Applications "$staging/Applications"
hdiutil create -quiet -ov -volname Vibecoder -srcfolder "$staging" -format UDZO "$name.dmg"
echo "$name.dmg"

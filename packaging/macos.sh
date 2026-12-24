#!/usr/bin/env bash
# Builds target/release/bundle/Vibecoder.app and a zip of it next to it.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
bundle="target/release/bundle"
app="$bundle/Vibecoder.app"

cargo build --release --locked

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/vibecoder "$app/Contents/MacOS/vibecoder"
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
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
codesign --force --sign - "$app"
ditto -c -k --keepParent "$app" "$bundle/Vibecoder-$version-macos-$(uname -m).zip"
echo "$app"

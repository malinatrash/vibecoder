# Builds an installer and a portable zip in target\bundle.
# Needs `cargo install --locked cargo-packager`.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

Set-Location (Join-Path $PSScriptRoot '..')
$version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "(.*)"').Groups[1].Value
$arch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'arm64' } else { 'x64' }
$bundle = 'target\bundle'
$name = "$bundle\Vibecoder-$version-windows-$arch"

New-Item -ItemType Directory -Force $bundle | Out-Null
cargo build --release --locked
cargo packager --release --formats nsis --out-dir target/packager
Move-Item -Force (Get-Item target\packager\*.exe) "$name-setup.exe"
Compress-Archive -Force -Path target\release\vibecoder.exe, README.md, LICENSE -DestinationPath "$name.zip"
Get-ChildItem $bundle

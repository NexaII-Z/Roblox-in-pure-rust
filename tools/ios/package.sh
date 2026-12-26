#!/usr/bin/env bash
# Wraps the built binary into an unsigned .ipa (sign it when installing).
set -euo pipefail
cd "$(dirname "$0")/../.."
bin=${1:-target/aarch64-apple-ios/release/rustudio}
out=target/ios
app="$out/Payload/rustudio.app"
rm -rf "$out"; mkdir -p "$app"
cp "$bin" "$app/rustudio"
cp tools/ios/Info.plist "$app/Info.plist"
cp api-dump.json "$app/"
icon=assets/icons/rustudio-1024.png
sips -z 120 120 "$icon" --out "$app/AppIcon60x60@2x.png" >/dev/null
sips -z 180 180 "$icon" --out "$app/AppIcon60x60@3x.png" >/dev/null
sips -z 152 152 "$icon" --out "$app/AppIcon76x76@2x~ipad.png" >/dev/null
plutil -lint "$app/Info.plist"
(cd "$out" && zip -qry rustudio-unsigned.ipa Payload)

#!/bin/bash
# macOS paketi: Apple Silicon ve Intel'de çalışan build/Tuy.app ve .dmg
set -euo pipefail
cd "$(dirname "$0")/.."
surum=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
hedefler=(aarch64-apple-darwin x86_64-apple-darwin)
export MACOSX_DEPLOYMENT_TARGET=12.0

rustup target add "${hedefler[@]}"
for hedef in "${hedefler[@]}"; do cargo build --release --locked --target "$hedef"; done

app=build/Tuy.app
rm -rf "$app" build/dmg
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" build/dmg
lipo -create -output "$app/Contents/MacOS/tuy" target/aarch64-apple-darwin/release/tuy target/x86_64-apple-darwin/release/tuy
sed "s/SURUM/$surum/" paket/Info.plist > "$app/Contents/Info.plist"
cp assets/tuy.icns "$app/Contents/Resources/tuy.icns"

# Geliştirici sertifikan varsa: IMZA="Developer ID Application: …" paket/macos.sh
if [ -n "${IMZA:-}" ]; then codesign --force --options runtime --timestamp --sign "$IMZA" "$app"; else codesign --force --sign - "$app"; fi
codesign --verify --strict "$app"

cp -R "$app" build/dmg/
ln -s /Applications build/dmg/Applications
dmg="build/Tuy-$surum-macos.dmg"
rm -f "$dmg"
# hdiutil bazen "Resource busy" der; birkaç kez dene
for n in 1 2 3 4 5; do hdiutil create -quiet -volname "Tüy" -srcfolder build/dmg -format UDZO "$dmg" && break; sleep 3; done
rm -rf build/dmg
ls -lh "$dmg"

#!/bin/sh
# Builds Orvale.app in the Orvale folder from the release programs in target/release, so macOS shows one app called
# Orvale with its icon. The launcher and the game both sit in Contents/MacOS; the launcher finds the game beside
# itself, so the game runs from the bundle too and shares its name and icon. Run by scripts/update_and_run.sh on a Mac
# after each build. Does nothing elsewhere.
set -e
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
[ "$(uname -s)" = "Darwin" ] || exit 0

SRC="$ROOT/target/release"
APP="$ROOT/Orvale.app"
MACOS="$APP/Contents/MacOS"
RES="$APP/Contents/Resources"

rm -rf "$APP"
mkdir -p "$MACOS" "$RES"
cp "$SRC/orvale_launcher" "$MACOS/orvale_launcher"
cp "$SRC/terrane_app" "$MACOS/terrane_app"
cp "$ROOT/brand/icon/orvale.icns" "$RES/orvale.icns"

cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Orvale</string>
  <key>CFBundleDisplayName</key><string>Orvale</string>
  <key>CFBundleIdentifier</key><string>com.orvale.app</string>
  <key>CFBundleExecutable</key><string>orvale_launcher</string>
  <key>CFBundleIconFile</key><string>orvale</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.1</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

# Ad-hoc signature: a bundle with no signature can be refused on Apple silicon.
codesign --force --sign - "$APP" >/dev/null 2>&1 || echo "codesign failed for $APP; it may not open." >&2
echo "$APP"

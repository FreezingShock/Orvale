#!/usr/bin/env bash
# Builds the Orvale installer for the system it runs on (Windows in Git Bash, macOS or Linux). GitHub runs it in
# .github/workflows/installers.yml; docs/kb/tooling/installers.md explains the whole path to players.
#
#   tools/installer/build.sh stage <folder>                    compile, and gather the program files in <folder>
#   tools/installer/build.sh pack <version> <folder> <output>  make the installer and update files from <folder>
#
# Needs Rust, Python 3 and the .NET 8 SDK. It installs vpk (Velopack's packer) for this user if it is missing.
set -euo pipefail

# Keep equal to the velopack version in crates/orvale_launcher/Cargo.toml.
VPK=1.2.161
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
HERE="$ROOT/tools/installer"
case "$(uname -s)" in
  Darwin) OS=mac ;;
  Linux) OS=linux ;;
  *) OS=windows ;;
esac

compile() { # compile [cargo arguments]
  # One cargo run for both programs: the launcher's `installer` feature then reaches the game through orvale_shell.
  (cd "$ROOT" && CARGO_PROFILE_RELEASE_INCREMENTAL=false cargo build --release --locked \
    -p orvale_game -p orvale_launcher --features orvale_launcher/installer "$@")
}

stage() {
  local out="$1" bin="${CARGO_TARGET_DIR:-$ROOT/target}" exe=""
  rm -rf "$out" && mkdir -p "$out/licences"
  case "$OS" in
    windows)
      exe=.exe
      # The C runtime goes inside the programs, so players need no Microsoft download.
      RUSTFLAGS="-C target-feature=+crt-static" compile --target x86_64-pc-windows-msvc
      cp "$bin/x86_64-pc-windows-msvc/release/"{orvale_launcher,terrane_app}"$exe" "$out/"
      ;;
    mac)
      # One app for Apple Silicon and Intel.
      export MACOSX_DEPLOYMENT_TARGET=11.0
      rustup target add aarch64-apple-darwin x86_64-apple-darwin
      compile --target aarch64-apple-darwin --target x86_64-apple-darwin
      for name in orvale_launcher terrane_app; do
        lipo -create -output "$out/$name" "$bin/"{aarch64,x86_64}"-apple-darwin/release/$name"
      done
      ;;
    linux)
      compile
      cp "$bin/release/"{orvale_launcher,terrane_app} "$out/"
      strip "$out/orvale_launcher" "$out/terrane_app"
      ;;
  esac
  cp "$ROOT"/crates/orvale_shell/assets/fonts/OFL-*.txt "$out/licences/"
  local python=python3
  "$python" -c '' 2>/dev/null || python=python
  "$python" "$HERE/licences.py" "$out/licences/rust-libraries.txt"
  ls -l "$out"
}

pack() {
  local version="$1" files="$2" out="$3"
  export PATH="$PATH:$HOME/.dotnet/tools" DOTNET_CLI_TELEMETRY_OPTOUT=1
  dotnet tool list -g | grep -q "^vpk  *$VPK " || dotnet tool update -g vpk --version "$VPK"
  mkdir -p "$out"
  local args=(pack --packId Orvale --packTitle Orvale --packAuthors Orvale --packVersion "$version"
    --packDir "$files" --outputDir "$out" --delta None)
  case "$OS" in
    windows)
      # The shortcut carries the same taskbar id as the running window (orvale_shell::taskbar).
      vpk "${args[@]}" --noPortable --mainExe orvale_launcher.exe --icon "$ROOT/brand/icon/orvale.ico" --aumid Orvale.Orvale \
        --splashImage "$HERE/splash.png" --splashProgressColor "#D9A94F"
      mv "$out/Orvale-win-Setup.exe" "$out/Orvale-Windows-Setup.exe"
      ;;
    mac)
      sed "s/@VERSION@/${version%%-*}/g" "$HERE/Info.plist" > "$out/Info.plist"
      # Apple's installer window shows each page on its own, so the title is written into the page.
      for page in welcome conclusion; do
        python3 - "$HERE/$page.html" "$ROOT/brand/logo/png/orvale-lockup-horizontal-1600.png" "$out/$page.html" <<'PY'
import base64, sys
page, title, out = sys.argv[1:]
data = "data:image/png;base64," + base64.b64encode(open(title, "rb").read()).decode()
open(out, "w", encoding="utf-8").write(open(page, encoding="utf-8").read().replace("@TITLE@", data))
PY
      done
      # "-" is the free ad hoc signature: Apple Silicon refuses to run a program with none.
      vpk "${args[@]}" --noPortable --mainExe orvale_launcher --icon "$ROOT/brand/icon/orvale.icns" \
        --plist "$out/Info.plist" --instWelcome "$out/welcome.html" --instConclusion "$out/conclusion.html" \
        --signAppIdentity - --signEntitlements "$HERE/orvale.entitlements"
      rm "$out/Info.plist" "$out/welcome.html" "$out/conclusion.html"
      # Install into the player's own Applications folder only. In the shared one the app belongs to the system, and both
      # the install and every update after it would ask for an administrator password.
      pkgutil --expand "$out/Orvale-osx-Setup.pkg" "$out/pkg"
      sed -i '' -e 's/enable_localSystem="true"/enable_localSystem="false"/' "$out/pkg/Distribution"
      grep -q 'enable_currentUserHome="true" enable_localSystem="false"' "$out/pkg/Distribution" \
        || { cat "$out/pkg/Distribution"; echo "The Mac package's install places are not as expected."; exit 1; }
      pkgutil --flatten "$out/pkg" "$out/Orvale-Mac.pkg"
      rm -r "$out/pkg" "$out/Orvale-osx-Setup.pkg"
      ;;
    linux)
      vpk "${args[@]}" --mainExe orvale_launcher --icon "$ROOT/brand/icon/png/orvale-icon-256.png" --categories Game
      mv "$out/Orvale.AppImage" "$out/Orvale-Linux.AppImage"
      ;;
  esac
  # Not needed by players or the updater.
  rm -f "$out"/assets.*.json "$out"/RELEASES*
  ls -l "$out"
}

case "${1:-}" in
  stage) [ $# -eq 2 ] && stage "$2" ;;
  pack) [ $# -eq 4 ] && pack "$2" "$3" "$4" ;;
  *) sed -n '2,8p' "$0"; exit 2 ;;
esac

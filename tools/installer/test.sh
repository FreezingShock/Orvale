#!/usr/bin/env bash
# Tests the installer on the machine it runs on: install version A, make a world, update to version B, and check that B
# is what runs and the world is still there. On Windows it also uninstalls and checks the world again.
#
#   tools/installer/test.sh <folder with A> <folder with B>     both made by build.sh pack
#
# It installs Orvale for real, so run it on a throwaway machine (GitHub's), never on a computer with a copy in use.
set -euo pipefail

A="$(cd "$1" && pwd)"
B="$(cd "$2" && pwd)"
fail() { echo "FAIL: $*" >&2; exit 1; }
if [ -z "${CI:-}" ] && [ -z "${ORVALE_INSTALL_TEST:-}" ]; then
  fail "this installs Orvale on this machine. Set ORVALE_INSTALL_TEST=1 if that is what you want."
fi

version_in() { # the version a folder's installer holds
  local file
  file="$(ls "$1"/Orvale-*-full.nupkg)"
  file="${file##*/Orvale-}"
  file="${file%-full.nupkg}"
  echo "${file%-win}" | sed -E 's/-(osx|linux)$//'
}

FEED="$B"
case "$(uname -s)" in
  Darwin)
    HOME_DIR="$HOME/Library/Application Support/Orvale"
    installer -pkg "$A/Orvale-Mac.pkg" -target CurrentUserHomeDirectory   # no password: it is this user's own folder
    APP="$HOME/Applications/Orvale.app/Contents/MacOS/orvale_launcher"
    codesign --verify --deep --strict --verbose=2 "$HOME/Applications/Orvale.app"
    lipo -archs "$APP"
    ls -ld "$HOME/Applications/Orvale.app"
    ;;
  Linux)
    HOME_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/orvale"
    mkdir -p "$HOME/orvale-test"
    APP="$HOME/orvale-test/Orvale-Linux.AppImage"
    cp "$A/Orvale-Linux.AppImage" "$APP"
    chmod +x "$APP"
    ;;
  *)
    HOME_DIR="$(cygpath "$APPDATA")/Orvale"
    FEED="$(cygpath -w "$B")"
    "$A/Orvale-Windows-Setup.exe" --silent
    ROOT="$(cygpath "$LOCALAPPDATA")/Orvale"
    APP="$ROOT/current/orvale_launcher.exe"
    ;;
esac
export ORVALE_UPDATE_FEED="$FEED"

REPORT="$HOME_DIR/install_check.txt"
check() { # check <what> <line that must be in the report>
  grep -qF -- "$2" "$REPORT" || { cat "$REPORT"; fail "$1: expected '$2'"; }
}
run() {
  rm -f "$REPORT"
  "$APP" "$@" || { cat "$REPORT" 2>/dev/null; fail "$* ended with an error"; }
  [ -f "$REPORT" ] || fail "$*: no report in $HOME_DIR"
  echo "--- $*"; cat "$REPORT"
}

[ -f "$APP" ] || fail "not installed at $APP"
OLD="$(version_in "$A")"; NEW="$(version_in "$B")"
echo "Updating $OLD to $NEW"

# Setup can leave a launcher open; it has no graphics here, but be sure nothing holds the files.
sleep 3
run --install-check
check "installed version" "version=$OLD"
check "the game is beside the launcher" "game=true"
check "the update is offered" "update=Some(NewVersion(\"$NEW\"))"

WORLD="$HOME_DIR/saves/seed_424242/player.sav"
mkdir -p "$(dirname "$WORLD")"
echo "installer test world" > "$WORLD"

run --install-update
for _ in $(seq 1 60); do
  sleep 2
  [ -f "$APP" ] || continue
  rm -f "$REPORT"
  "$APP" --install-check >/dev/null 2>&1 || continue
  grep -qF "version=$NEW" "$REPORT" 2>/dev/null && break
done
echo "--- after the update"; cat "$REPORT"
check "updated version" "version=$NEW"
check "nothing newer is offered" "update=Some(UpToDate)"
check "the game is beside the launcher" "game=true"
grep -q "installer test world" "$WORLD" || fail "the update lost the world"

if [ -n "${ROOT:-}" ]; then
  "$ROOT/Update.exe" uninstall --silent || fail "uninstall"
  sleep 5
  [ ! -f "$APP" ] || fail "uninstall left the program"
  grep -q "installer test world" "$WORLD" || fail "uninstall deleted the world"
  echo "Uninstalled; the world is still there."
fi
echo "PASS: $OLD to $NEW, world kept."

#!/bin/sh
# Mac and Linux version of update_and_run.bat: pull main, build the launcher and the game, open the launcher.
# Orvale.command and scripts/update_and_run.command run this. The launcher runs it again after an update, with
# ORVALE_RELAUNCH set. A failure prints the reason here and, on a Mac, shows a dialog. The build's output
# goes to build_log.txt in this folder.
cd "$(dirname "$0")/.." || exit 1
ROOT="$PWD"
LOG="$ROOT/build_log.txt"

fail() {
  echo "$1"
  if command -v osascript >/dev/null 2>&1; then
    osascript -e "display alert \"Orvale did not start\" message \"$1\"" >/dev/null 2>&1
  fi
  exit 1
}

# A build that is already running (a second double-click during an update, say) must not start another. The build
# writes launcher.building in this folder while it runs. If that marker is recent, ask the open launcher to show its
# window, and stop. A marker more than 20 minutes old is left over from a build that was stopped, so it is ignored.
BUILDING="$ROOT/launcher.building"
if [ -n "$(find "$BUILDING" -mmin -20 2>/dev/null)" ]; then
  if [ "$(uname -s)" = "Darwin" ]; then
    CONFIG="$HOME/Library/Application Support/Orvale"
  else
    CONFIG="${XDG_CONFIG_HOME:-$HOME/.config}/orvale"
  fi
  mkdir -p "$CONFIG" 2>/dev/null
  echo raise > "$CONFIG/launcher.raise" 2>/dev/null
  echo "Orvale is already updating. Its window has been brought forward."
  exit 0
fi
date > "$BUILDING"
# Also clear the marker when the script is stopped by a signal (Terminal closed, Ctrl-C, a logout).
trap 'rm -f "$BUILDING"' EXIT
trap 'rm -f "$BUILDING"; exit 1' INT TERM HUP


# A Mac started from Finder has a bare PATH, so look where the usual installs put cargo and git.
PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
export PATH
# Pin the output folder, as the .bat does, so a CARGO_TARGET_DIR or cargo config elsewhere cannot move the launcher.
CARGO_TARGET_DIR="$ROOT/target"
export CARGO_TARGET_DIR

if ! command -v git >/dev/null 2>&1; then
  fail "Git is not installed. Run xcode-select --install in Terminal, then try again."
fi
if ! command -v cargo >/dev/null 2>&1; then
  fail "Rust is not installed. Install it from https://rustup.rs and run this again."
fi

if ! git switch main; then
  fail "Could not switch to main. Commit or stash local changes first."
fi
# Say what actually went wrong. A failed download (no network, GitHub unreachable) is not a diverged branch, so check
# that first. Quotes are stripped from git's text because it goes into the AppleScript alert below.
if ! PULL_ERR="$(git pull --ff-only 2>&1)"; then
  if ! git fetch --quiet origin main >/dev/null 2>&1; then
    fail "Could not reach GitHub to update main. Check the internet connection, then open Orvale again."
  fi
  AHEAD="$(git rev-list --count origin/main..HEAD 2>/dev/null)"
  if [ "${AHEAD:-0}" -gt 0 ]; then
    fail "Local main has $AHEAD commit(s) that are not on GitHub, so it cannot update. Ask Claude to sort it out."
  fi
  REASON="$(printf '%s\n' "$PULL_ERR" | grep -E 'error|fatal|Aborting' | head -n 1)"
  [ -n "$REASON" ] || REASON="$(printf '%s' "$PULL_ERR" | tail -n 1)"
  fail "git pull failed: $(printf '%s' "$REASON" | tr -d '"')"
fi

HEAD_NOW="$(git rev-parse HEAD)"
LAUNCHER="$ROOT/target/release/orvale_launcher"
GAME="$ROOT/target/release/terrane_app"
# Same stamp the .bat writes: the commit the last successful build came from.
STAMP="$ROOT/target/built_head.txt"
# Written when a build of HEAD fails; the launcher keeps Play locked until a build of that commit succeeds.
FAILED="$ROOT/target/build_failed.txt"
FALLBACK=""

# The first source file under crates/ (or the workspace manifests) that is newer than the game, if any. A successful
# build always relinks the game, so a newer source means cargo left an old game in place. That game is never started.
newer_source() {
  find "$ROOT/crates" "$ROOT/Cargo.toml" "$ROOT/Cargo.lock" -type f \
    \( -name '*.rs' -o -name '*.toml' -o -name '*.wgsl' -o -name '*.lock' \) -newer "$GAME" 2>/dev/null | head -1
}

# The build is skipped only when the last successful build was of this exact commit, both programs are there, no
# failure is recorded for it, and no source has changed since the game was built.
up_to_date() {
  [ -x "$LAUNCHER" ] && [ -x "$GAME" ] && [ -f "$STAMP" ] && [ "$(cat "$STAMP")" = "$HEAD_NOW" ] \
    && [ ! -f "$FAILED" ] && [ -z "$(newer_source)" ]
}

if up_to_date; then
  echo "Orvale is already up to date. Skipping the build."
elif echo "Building Orvale. The first build downloads crates and takes a few minutes..." \
  && cargo build --release -p orvale_launcher -p orvale_game > "$LOG" 2>&1; then
  if [ ! -x "$LAUNCHER" ]; then
    echo "Launcher missing after build: $LAUNCHER" >> "$LOG"
    fail "The build finished but the launcher is missing. Details are in build_log.txt."
  fi
  if [ ! -x "$GAME" ]; then
    echo "Game missing after build: $GAME" >> "$LOG"
    fail "The build finished but the game is missing. Details are in build_log.txt."
  fi
  if [ -n "$(newer_source)" ]; then
    echo "Game not rebuilt: $(newer_source) is newer than $GAME" >> "$LOG"
    fail "The build finished but the game was not rebuilt from the latest sources. Details are in build_log.txt."
  fi
  mkdir -p "$ROOT/target" && echo "$HEAD_NOW" > "$STAMP"
  rm -f "$FAILED"
else
  mkdir -p "$ROOT/target" && echo "$HEAD_NOW" > "$FAILED"
  # cargo leaves the old programs in place when a build fails, so the last good version can still be started.
  # Exit code 3 tells Orvale.command and the launcher that the previous version was started, not the new one.
  if [ -x "$LAUNCHER" ] && [ -x "$GAME" ]; then
    FALLBACK=1
    echo "BUILD FAILED. Starting the previous version of Orvale. The errors are in build_log.txt."
  else
    fail "BUILD FAILED. The errors are in build_log.txt in the Orvale folder."
  fi
fi

if [ ! -x "$LAUNCHER" ]; then
  echo "Launcher missing: $LAUNCHER" >> "$LOG"
  fail "The launcher is missing. Details are in build_log.txt."
fi
if [ -n "$FALLBACK" ] && command -v osascript >/dev/null 2>&1; then
  # Shown without waiting, so the launcher is not held up by the dialog.
  osascript -e "display alert \"Orvale started the previous version\" message \"The new build failed. The errors are in build_log.txt in the Orvale folder.\"" >/dev/null 2>&1 &
fi

# Start the launcher with its output in launcher_log.txt. The old version sent that to /dev/null, so a launcher
# that quit at once left no trace. Now it is checked after a moment, and if it has already quit, the dialog says so.
LAUNCHER_LOG="$ROOT/launcher_log.txt"
# On a Mac, start the copy inside Orvale.app, so the launcher and the game show as one app called Orvale.
START="$LAUNCHER"
if [ "$(uname -s)" = "Darwin" ]; then
  if ! sh "$ROOT/scripts/make_mac_app.sh" >> "$LOG" 2>&1; then
    fail "Could not make Orvale.app. The details are in build_log.txt."
  fi
  START="$ROOT/Orvale.app/Contents/MacOS/orvale_launcher"
fi
nohup "$START" > "$LAUNCHER_LOG" 2>&1 < /dev/null &
PID=$!
sleep 3
if ! kill -0 "$PID" 2>/dev/null; then
  wait "$PID"
  status=$?
  fail "The launcher quit straight after it started (exit code $status). Its output is in launcher_log.txt in the Orvale folder."
fi
echo "Orvale launcher is running (process $PID). Its output goes to launcher_log.txt."
if [ -n "$FALLBACK" ]; then
  exit 3
fi

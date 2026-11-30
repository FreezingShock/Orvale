#!/bin/sh
# Mac and Linux version of update_and_run.bat: pull main, build the launcher and the game, open the launcher.
# Orvale.command and update_and_run.command run this. The launcher runs it again after an update, with
# ORVALE_RELAUNCH set. A failure prints the reason here and, on a Mac, shows a dialog. The build's output
# goes to build_log.txt in this folder.
cd "$(dirname "$0")" || exit 1
ROOT="$PWD"
LOG="$ROOT/build_log.txt"

fail() {
  echo "$1"
  if command -v osascript >/dev/null 2>&1; then
    osascript -e "display alert \"Orvale did not start\" message \"$1\"" >/dev/null 2>&1
  fi
  exit 1
}

# When the launcher restarts itself after an update, give its window a moment to close, so the binary can be rebuilt.
if [ -n "${ORVALE_RELAUNCH:-}" ]; then sleep 3; fi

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
if ! git pull --ff-only; then
  fail "git pull failed. Local main has diverged from GitHub; ask Claude to sort it out."
fi

echo "Building Orvale. The first build downloads crates and takes a few minutes..."
if ! cargo build --release -p orvale_launcher -p terrane_app > "$LOG" 2>&1; then
  fail "BUILD FAILED. The errors are in build_log.txt in the Orvale folder."
fi

LAUNCHER="$ROOT/target/release/orvale_launcher"
if [ ! -x "$LAUNCHER" ]; then
  echo "Launcher missing after build: $LAUNCHER" >> "$LOG"
  fail "The build finished but the launcher is missing. Details are in build_log.txt."
fi

nohup "$LAUNCHER" >/dev/null 2>&1 &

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
if ! git pull --ff-only; then
  fail "git pull failed. Local main has diverged from GitHub; ask Claude to sort it out."
fi

echo "Building Orvale. The first build downloads crates and takes a few minutes..."
HEAD_NOW="$(git rev-parse HEAD)"
if ! cargo build --release -p orvale_launcher -p orvale_game > "$LOG" 2>&1; then
  # Record the failure against this commit, so the launcher keeps Play locked until a build succeeds.
  mkdir -p "$ROOT/target" && echo "$HEAD_NOW" > "$ROOT/target/build_failed.txt"
  fail "BUILD FAILED. The errors are in build_log.txt in the Orvale folder."
fi
# Same stamp the .bat writes: the commit this build came from, and no failure left for it.
mkdir -p "$ROOT/target" && echo "$HEAD_NOW" > "$ROOT/target/built_head.txt"
rm -f "$ROOT/target/build_failed.txt"

LAUNCHER="$ROOT/target/release/orvale_launcher"
if [ ! -x "$LAUNCHER" ]; then
  echo "Launcher missing after build: $LAUNCHER" >> "$LOG"
  fail "The build finished but the launcher is missing. Details are in build_log.txt."
fi

# Start the launcher with its output in launcher_log.txt. The old version sent that to /dev/null, so a launcher
# that quit at once left no trace. Now it is checked after a moment, and if it has already quit, the dialog says so.
LAUNCHER_LOG="$ROOT/launcher_log.txt"
nohup "$LAUNCHER" > "$LAUNCHER_LOG" 2>&1 < /dev/null &
PID=$!
sleep 3
if ! kill -0 "$PID" 2>/dev/null; then
  wait "$PID"
  status=$?
  fail "The launcher quit straight after it started (exit code $status). Its output is in launcher_log.txt in the Orvale folder."
fi
echo "Orvale launcher is running (process $PID). Its output goes to launcher_log.txt."

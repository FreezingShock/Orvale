#!/bin/sh
# Mac and Linux version of update_and_run.bat: pull main, build the launcher and the game, open the launcher.
set -e
cd "$(dirname "$0")"
git switch main
git pull --ff-only
cargo build --release -p orvale_launcher -p terrane_app
nohup ./target/release/orvale_launcher >/dev/null 2>&1 &

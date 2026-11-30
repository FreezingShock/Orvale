#!/bin/sh
# Mac and Linux version of update_and_run.bat: pull the latest main and start the game.
set -e
cd "$(dirname "$0")"
git switch main
git pull --ff-only
cargo run --release -p terrane_app -- "$@"

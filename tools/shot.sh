#!/bin/sh
# Fast headless captures on a Linux box (Xvfb + software Vulkan). Run from the repo root after
# `cargo build --release -p orvale_game` (see tools/setup_linux.sh for the packages).
#
#   tools/shot.sh ui   <preset,preset,...> [crop x,y,w,h]   interface only: no world load (about 5 s for a batch)
#   tools/shot.sh game <preset,preset,...> [view chunks]    in-game, world streamed only that far (default 3)
#
# Pictures land in /tmp/orvale-shots/<mode>/captures/. List several presets in one call: the start-up
# cost is paid once. UI mode draws the panel and tooltip exactly as the game does, over a plain backdrop.
set -e
mode=$1; presets=$2; extra=$3
[ -n "$presets" ] || { sed -n '2,9p' "$0"; exit 1; }
bin=${TERRANE_BIN:-$(pwd)/target/release/terrane_app}
out=/tmp/orvale-shots/$mode
mkdir -p "$out" && cd "$out"
export WGPU_BACKEND=vulkan TERRANE_CAPTURE="preset:$presets" TERRANE_CAPTURE_SIZE=${SIZE:-1280x720}
case $mode in
  ui) export TERRANE_CAPTURE_UI=1; [ -z "$extra" ] || export TERRANE_CAPTURE_CROP=$extra ;;
  game) export TERRANE_CAPTURE_VIEW=${extra:-3} ;;
  *) echo "mode is ui or game"; exit 1 ;;
esac
xvfb-run -a -s "-screen 0 1280x720x24" "$bin" 2>&1 | grep -E "^saved|panic|capture failed" || true

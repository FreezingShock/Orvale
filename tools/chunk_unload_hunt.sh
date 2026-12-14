#!/bin/sh
# Long realistic session in the real game (cloud, Xvfb + lavapipe); logs chunk inserts, stream and frames.
# Usage: tools/chunk_unload_hunt.sh [outdir]. Reads the report for FAIL lines (holes, replays).
set -u
out=${1:-/tmp/hunt}; mkdir -p "$out/cfg/orvale"
printf 'cheats = true\n' > "$out/cfg/orvale/settings.txt"
XDG_CONFIG_HOME="$out/cfg" TERRANE_INPUT=docs/workflow/input-scripts/chunk_unload_hunt.input TERRANE_INPUT_OUT="$out" \
TERRANE_CHUNK_LOG="$out/chunk.log" TERRANE_STREAM_LOG=1 \
xvfb-run -a -s "-screen 0 1280x800x24" sh -c "target/release/terrane_app 7 2>$out/stderr.txt"
echo "exit $?"
grep -c PASS "$out/report.txt"; grep FAIL "$out/report.txt" | head -20
grep -c "hole opened" "$out/stderr.txt"

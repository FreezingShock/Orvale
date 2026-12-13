#!/bin/sh
# Long-play audit run (cloud, Xvfb + lavapipe). Usage: tools/audit_long_play.sh [outdir]
# Runs docs/workflow/input-scripts/long_play_audit.input with frame, memory and GPU logs; prints a summary.
set -u
out=${1:-/tmp/longplay}; mkdir -p "$out/cfg/orvale"
printf 'cheats = true\n' > "$out/cfg/orvale/settings.txt"
XDG_CONFIG_HOME="$out/cfg" TERRANE_INPUT=docs/workflow/input-scripts/long_play_audit.input TERRANE_INPUT_OUT="$out" \
TERRANE_FRAME_LOG="$out/frame.log" TERRANE_MEM_LOG="$out/mem.log" TERRANE_CHUNK_LOG="$out/chunk.log" TERRANE_GPU_TIME=1 \
xvfb-run -a -s "-screen 0 1280x800x24" sh -c "target/release/terrane_app 7 2>$out/stderr.txt"
echo "exit $?"
grep -c PASS "$out/report.txt"; grep FAIL "$out/report.txt" | head
grep "^log" "$out/report.txt" | cut -c1-60,150-260 | head -60
awk '{for(i=1;i<=NF;i++){if($i~/^t=/)t=$i; if($i~/^os_private_mb=/)p=$i; if($i~/^heap_live_mb=/)h=$i; if($i~/^chunks=/)c=$i}} NR%15==1{print t,p,h,c}' "$out/mem.log"

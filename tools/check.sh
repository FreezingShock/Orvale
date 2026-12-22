#!/bin/sh
# Fast local check: a smoke script plus screenshots of fixed scenes, compared with the shared baseline in the repo
# (docs/workflow/baselines/cloud/). Use it while you work; full captures, benches and the PC run are for the end.
# Linux only (Xvfb + software Vulkan; tools/setup_linux.sh on a fresh box, python3 with PIL). It says nothing about
# frame times or the GPU look: those are scripts/perf_baseline.ps1 and scripts/gpu_check.ps1 on the PC.
#
#   tools/check.sh                      build, run every group, compare. Exit 0 = nothing moved.
#   tools/check.sh ui gallery           only those groups (ui gallery world smoke)
#   tools/check.sh --accept [groups]    after you LOOKED at the new pictures: make them the baseline (commit it)
#
# Groups: ui (menus and HUD over the near ground), gallery (every block-art patch, a fixed lab), world (seed 7 poses; they go
# stale when world generation changes, and then the check fails with WORLD CHANGED), smoke (launch_smoke.input).
# Pictures: ${OUT:-/tmp/orvale-check}. CHECK_NO_BUILD=1 uses the binary as it is. TERRANE_BIN=<path> another one.
set -u
cd "$(dirname "$0")/.." || exit 2
root=$(pwd)
accept=0
[ "${1:-}" = "--accept" ] && { accept=1; shift; }
groups=${*:-"ui gallery world smoke"}
for g in $groups; do
  case $g in ui|gallery|world|smoke) ;; *) echo "unknown group '$g' (ui gallery world smoke)"; exit 2 ;; esac
done
out=${OUT:-/tmp/orvale-check}
base=$root/docs/workflow/baselines/cloud
bin=${TERRANE_BIN:-$root/target/release/terrane_app}
start=$(date +%s)
rm -rf "$out" && mkdir -p "$out"
has() { case " $groups " in *" $1 "*) return 0 ;; *) return 1 ;; esac; }
failed=0

if [ "${CHECK_NO_BUILD:-0}" != 1 ] && [ -z "${TERRANE_BIN:-}" ]; then
  sh tools/quiet.sh check-build cargo build --release -p orvale_game --locked || exit 1
fi
[ -x "$bin" ] || { echo "no $bin: cargo build --release -p orvale_game"; exit 1; }

# A fixed clock so animation stands still; each launch gets a private settings folder (never a real settings file).
export WGPU_BACKEND=vulkan TERRANE_FIXED_CLOCK=1

# run <group> [VAR=VALUE ...]: one hidden launch in $out/<group>, seed 7. The groups run side by side.
run() {
  d=$out/$1; shift
  mkdir -p "$d"
  (cd "$d" && env XDG_CONFIG_HOME="$d/xdg" ORVALE_CONFIG_DIR="$d/xdg/orvale" "$@" \
    timeout 600 xvfb-run -a -s "-screen 0 1280x720x24" "$bin" 7 >log.txt 2>&1)
  status=$?
  echo "  $(basename "$d") ran, $(($(date +%s) - start))s"
  if [ $status -ne 0 ]; then
    echo "FAIL $(basename "$d"): the game exited $status"
    grep -E 'panic|FAIL|capture failed|unknown preset' "$d/log.txt" "$d"/report.txt 2>/dev/null | head -5
    return 1
  fi
}
for g in $groups; do
  mkdir -p "$out/$g/xdg/orvale" && echo 'cheats = true' >"$out/$g/xdg/orvale/settings.txt"
done

# The digest runs first: it is a cargo build, and it should not fight the game launches for cores.
if has world; then
  digest=$(cargo run --release -q -p orvale_core --bin digest 2>/dev/null | awk '$1 == "seed" && $2 == "7:" { print $3 }')
  [ -n "$digest" ] || { echo "FAIL world: could not compute the world digest"; failed=1; }
  mkdir -p "$out/world" && echo "$digest" >"$out/world/digest.txt"
  if [ $accept = 0 ] && [ -f "$base/world.digest" ] && [ "$(cat "$base/world.digest")" != "$digest" ]; then
    echo "FAIL world: WORLD CHANGED (seed 7 digest $(cat "$base/world.digest") -> $digest). World poses and scripts may be stale:"
    echo "     look at $out/world/captures, fix any pose that now sits in a wall, then tools/check.sh --accept world"
    failed=1
  fi
fi

pids=""
if has ui; then run ui TERRANE_CAPTURE=preset:hud_tip,hud_hotbar,hud_pack,spawn+pause,spawn+options TERRANE_CAPTURE_VIEW=1 TERRANE_CAPTURE_HOLD=4 & pids="$pids $!"; fi
if has gallery; then run gallery TERRANE_CAPTURE=preset:block_gallery_wide+d=36+h=13,block_gallery+d=36+h=13 TERRANE_BLOCK_GALLERY=1 TERRANE_CAPTURE_VIEW=2 & pids="$pids $!"; fi
if has world; then run world TERRANE_CAPTURE=preset:spawn,shadow_close TERRANE_CAPTURE_VIEW=3 & pids="$pids $!"; fi
if has smoke; then run smoke TERRANE_INPUT="$root/docs/workflow/input-scripts/launch_smoke.input" TERRANE_INPUT_OUT="$out/smoke" & pids="$pids $!"; fi
for p in $pids; do wait "$p" || failed=1; done

pictures=""
for g in $groups; do [ "$g" = smoke ] || pictures="$pictures $g"; done
if [ $accept = 1 ]; then
  [ $failed = 0 ] || { echo "not accepted: a run failed"; exit 1; }
  [ -z "$pictures" ] || python3 -I tools/check_compare.py --accept "$out" "$base" $pictures || exit 1
  has world && cp "$out/world/digest.txt" "$base/world.digest"
  echo "baseline updated in $base (took $(($(date +%s) - start))s). Commit it with the change that moved it."
  exit 0
fi
if [ -n "$pictures" ]; then
  python3 -I tools/check_compare.py "$out" "$base" $pictures || failed=1
fi
[ $failed = 0 ] && word=PASS || word=CHECK
echo "$word in $(($(date +%s) - start))s. Pictures: $out"
exit $failed

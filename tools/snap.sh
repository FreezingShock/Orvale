#!/bin/sh
# Cloud 3D snapshots of any spot, in seconds a view instead of minutes (Xvfb + software Vulkan). Many views in one launch.
# Build once: cargo build --release -p orvale_game   (packages: tools/setup_linux.sh)
#
#   tools/snap.sh views.txt          or     printf 'a 10 70 20 at 10 62 30\n' | tools/snap.sh -
#
# One view a line (blank lines and # comments are skipped). Coordinates are world blocks, y is the EYE height:
#   name  x y z  yaw pitch   [h=17] [d=36] [wx=rain]    yaw and pitch in DEGREES: yaw 0 looks along +x, 90 along +z; pitch + is up
#   name  x y z  at tx ty tz [h=17] [d=36] [wx=rain]    the eye at x y z looks at the point tx ty tz (easiest to aim)
# Options after the numbers: h=<hour 0-24>, d=<day of year>, wx=<rain|storm|snow|cloudy|fog|clear>.
#
# Creatures are cleared and frozen in every view unless its name starts with "pens": name a view pens_<x> to see the
# Garden's farm animals (they stand in the paddock by the first picture).
#
# Environment (all optional):
#   DIM=garden   shoot inside a dimension (a number or part of its Hold key: 1, garden). Default: the home world.
#   SEED=2026    world seed (default 7, what the presets use).
#   VIEW=4,2     chunks of full-detail terrain round each view, then coarser rings: 4,2 gives a horizon for about
#                +3 s a view. VIEW=3 alone is the fastest (about 4 s a view, no far terrain: a flat horizon).
#   SIZE=1280x720   OUT=/tmp/orvale-snap/out   CLEAN=0 (keep the HUD and toasts; the default shows the world only)
#   TERRANE_BIN=<path to terrane_app>   SNAP_HOME=<folder whose cache/gen keeps generated chunks between runs>
# Prints one line a picture: its path, seconds since launch, seconds for this view. Look at them with the Read tool.
set -e
spec=$1
[ -n "$spec" ] || { sed -n '2,25p' "$0"; exit 1; }
[ "$spec" = "-" ] && { spec=$(mktemp); cat > "$spec"; }
bin=${TERRANE_BIN:-$(cd "$(dirname "$0")/.." && pwd)/target/release/terrane_app}
[ -x "$bin" ] || { echo "no $bin: cargo build --release -p orvale_game"; exit 1; }
home=${SNAP_HOME:-${XDG_CACHE_HOME:-$HOME/.cache}/orvale-snap}
out=${OUT:-/tmp/orvale-snap/out}
mkdir -p "$home" "$out"
script=$home/views.script
echo "out $out" > "$script"
awk '
function deg(r) { return r * 3.14159265358979 / 180 }
{ sub(/#.*/, ""); if (NF == 0) next }
{
  name = $1; x = $2; y = $3; z = $4; n = 5
  if ($5 == "at") {
    dx = $6 - x; dy = $7 - y; dz = $8 - z; n = 9
    yaw = atan2(dz, dx); pitch = atan2(dy, sqrt(dx * dx + dz * dz))
  } else { yaw = deg($5); pitch = deg($6); n = 7 }
  for (i = n; i <= NF; i++) name = name "+" $i
  printf "shot %s %s %s %s %.5f %.5f\n", name, x, y, z, yaw, pitch
}' "$spec" >> "$script"
cd "$home"
export WGPU_BACKEND=vulkan TERRANE_CAPTURE="$script" TERRANE_CAPTURE_SIZE=${SIZE:-1280x720}
export TERRANE_CAPTURE_VIEW=${VIEW:-4,2} TERRANE_CAPTURE_DIRECT=1 TERRANE_NO_VOID_RESCUE=1
[ "${CLEAN:-1}" = 0 ] || export TERRANE_CAPTURE_CLEAN=1
[ -z "$DIM" ] || export TERRANE_CAPTURE_DIM=$DIM
xvfb-run -a -s "-screen 0 1280x720x24" "$bin" ${SEED:-7} 2>&1 | grep -E "^saved|panic|TERRANE_CAPTURE|capture failed" || true

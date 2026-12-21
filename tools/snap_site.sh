#!/bin/sh
# Outside, inside and look-up views of Garden building sites that never sit in a tree crown or a wall.
# The views come from the ignored test `site_views` (crates/orvale_core/src/garden_layout/audit_buildings.rs): per site
# a front, left, right and back approach, one view from inside and one looking up. Every eye stands in open air with a
# clear sight line; a view with no clear spot within 40 blocks is listed as skipped (a sign the site is buried).
#
#   tools/snap_site.sh weaver           one kind: windmill barn silo shed greatbarn well study cookhouse weaver fletcher growerhome
#   tools/snap_site.sh                  every site (about 6 views each, 4 s a view)
#   OUT=/mnt/project-files/<slug> tools/snap_site.sh fletcher     where the pictures go (default /tmp/orvale-snap/out)
#
# Then look at the sheet: <OUT>/sheet_<kind>.png (a contact sheet, if python3 with PIL exists) or the single shots.
# Build first: cargo build --release -p orvale_game   (tools/setup_linux.sh on a fresh box). Needs the game binary like snap.sh.
set -e
cd "$(dirname "$0")/.."
kind=$1
views=$(mktemp)
SITE=$kind cargo test --release -q -p orvale_core site_views -- --ignored --nocapture 2>/dev/null \
  | grep -E '^(VIEW|# )' > "$views.all" || true
grep '^# ' "$views.all" | sed 's/^/skipped: /' || true
grep '^VIEW ' "$views.all" | sed 's/^VIEW //' > "$views"
[ -s "$views" ] || { echo "no views (unknown site kind '$kind'?)"; exit 1; }
export DIM=${DIM:-garden} VIEW=${VIEW:-3} OUT=${OUT:-/tmp/orvale-snap/out}
tools/snap.sh "$views"
python3 - "$OUT" "$kind" <<'PY' || true
import sys, glob, os
try:
    from PIL import Image
except ImportError:
    sys.exit(0)
out, kind = sys.argv[1], sys.argv[2] or "all"
files = sorted(f for f in glob.glob(os.path.join(out, "*.png")) if "sheet" not in f and kind in os.path.basename(f))
if not files:
    sys.exit(0)
ims = [Image.open(f).convert("RGB").resize((640, 360)) for f in files[:12]]
cols = 3
rows = (len(ims) + cols - 1) // cols
sheet = Image.new("RGB", (640 * cols, 360 * rows))
for i, im in enumerate(ims):
    sheet.paste(im, ((i % cols) * 640, (i // cols) * 360))
path = os.path.join(out, "sheet_%s.png" % kind)
sheet.save(path)
print("sheet", path)
PY

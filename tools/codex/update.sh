#!/usr/bin/env bash
# Rebuild the Orvale Codex from origin/main when its content changed.
#   tools/codex/update.sh [out_dir] [--force]
# Writes <out_dir>/index.html and <out_dir>/last_commit.txt. Exit 0 = rebuilt, 3 = nothing changed.
# Content it watches: items, blocks, stats, sets, glyphs, item models, enchants, reforges, talismans, equipment, companions (crates/orvale_core), lore (tools/codex,
# docs/game/LORE.md) and the glyph tools. Add a new content table to codexdump and it shows up with no Codex edit.
set -euo pipefail
OUT="${1:-/mnt/project-files/codex}"; FORCE="${2:-}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$ROOT"
mkdir -p "$OUT"
git fetch -q origin main && git checkout -q --detach origin/main
HEAD=$(git rev-parse --short origin/main)
LAST=$(cat "$OUT/last_commit.txt" 2>/dev/null || true)
if [ -n "$LAST" ] && [ "$FORCE" != "--force" ]; then
  if git diff --quiet "$LAST" origin/main -- crates/orvale_core tools/codex tools/glyphs docs/game/LORE.md 2>/dev/null; then
    echo "codex: no content change since $LAST"; exit 3; fi
fi
python3 -c "import PIL, fontTools, brotli" 2>/dev/null || pip install -q pillow fonttools brotli
cargo run -q --release -p orvale_core --bin codexdump > /tmp/codex.json
( cd "$OUT" && CODEX_COMMIT="$HEAD" python3 "$ROOT/tools/codex/build.py" /tmp/codex.json >/dev/null )
echo "$HEAD" > "$OUT/last_commit.txt"
echo "codex: rebuilt at $HEAD -> $OUT/index.html"

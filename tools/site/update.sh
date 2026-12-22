#!/usr/bin/env bash
# Refresh the website from the code you have checked out: items, recipes, stats, models, versions and tags.
#   tools/site/update.sh            writes the generated files into site/
#   tools/site/update.sh <folder>   also copies the finished site there (for publishing)
# Needs gh, python3 (Pillow, fonttools, brotli) and cargo. Then open site/index.html in a browser.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$ROOT"
TMP=$(mktemp -d); trap 'rm -rf "$TMP"' EXIT
REPO=repos/FreezingShock/Orvale
python3 -c "import PIL, fontTools, brotli" 2>/dev/null || pip install -q pillow fonttools brotli
pages() { # one JSON array a page, until a short page
  local n=1; while :; do gh api "$1?per_page=100&page=$n" > "$TMP/page"; cat "$TMP/page"
    [ "$(python3 -c 'import json,sys;print(len(json.load(open(sys.argv[1]))))' "$TMP/page")" -lt 100 ] && break; n=$((n+1)); done; }
pages "$REPO/releases" | python3 -c 'import json,sys;d=json.JSONDecoder();s=sys.stdin.read().strip();o=[]
while s: v,i=d.raw_decode(s);o+=v;s=s[i:].strip()
print(json.dumps(o))' > "$TMP/releases.json"
pages "$REPO/tags" | grep -oE '"name": ?"[^"]+"' | cut -d'"' -f4 > "$TMP/tags.txt"
cargo run -q --release -p orvale_core --bin codexdump > "$TMP/codex.json"
cargo run -q --release -p orvale_core --bin wikidump > "$TMP/wiki.json"
python3 tools/site/build.py "$TMP/codex.json" "$TMP/wiki.json" "$TMP/releases.json" "$TMP/tags.txt"
if [ $# -gt 0 ]; then mkdir -p "$1"; cp -r site/. "$1/"; echo "site: copied to $1"; fi

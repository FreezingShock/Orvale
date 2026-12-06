#!/usr/bin/env sh
# Regenerate the bundled Updates snapshot the game shows (crates/orvale_core/data/updates.tsv).
# Run from a checkout with full history and tags: git fetch --unshallow --tags origin main.
set -e
root="$(cd "$(dirname "$0")/.." && pwd)"
git -C "$root" log -n 1000 --no-merges --date=format:'%Y-%m-%d %H:%M' --format='%h%x09%ad%x09%s%x09%D' origin/main \
  > "$root/crates/orvale_core/data/updates.tsv"
echo "Wrote $(wc -l < "$root/crates/orvale_core/data/updates.tsv") commits to crates/orvale_core/data/updates.tsv"

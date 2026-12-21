#!/usr/bin/env sh
# Regenerate the bundled Updates snapshot the game shows (crates/orvale_shell/data/updates.tsv).
# Run from a checkout with full history and tags: git fetch --unshallow --tags origin main.
set -e
root="$(cd "$(dirname "$0")/.." && pwd)"
git -C "$root" log -n 1000 --no-merges --date=format:'%Y-%m-%d %H:%M' --format='%h%x09%ad%x09%s%x09%D' origin/main \
  > "$root/crates/orvale_shell/data/updates.tsv"
echo "Wrote $(wc -l < "$root/crates/orvale_shell/data/updates.tsv") commits to crates/orvale_shell/data/updates.tsv"
# The player notes in the PR bodies (a "## Player notes" section), as `hash<TAB>line` rows.
# No newline between %x1f fields matters here: the Rust parser reads the same format as the launcher does.
git -C "$root" log -n 1000 --no-merges --format='%h%x1f%B%x1e' origin/main | python3 - "$root/crates/orvale_shell/data/notes.tsv" <<'PY'
import re, sys
out = []
for rec in sys.stdin.read().split("\x1e"):
    if "\x1f" not in rec:
        continue
    h, body = rec.strip().split("\x1f", 1)
    inside = False
    for line in body.splitlines():
        t = line.strip()
        low = t.lstrip("#").strip().lower()
        if not inside:
            inside = low.startswith("player note") and (t.startswith("#") or t.endswith(":"))
            continue
        if t.startswith("#") or t.startswith("---"):
            break
        m = re.match(r"[-*] (.+)", t)
        if m:
            note = m.group(1).replace("`", "").strip()
            note = note[:1].upper() + note[1:]
            note += "" if note[-1] in ".!?" else "."
            out.append(f"{h}\t{note}")
        elif not t and out and out[-1].startswith(h + "\t"):
            break
open(sys.argv[1], "w").write("\n".join(out) + ("\n" if out else ""))
print(f"Wrote {len(out)} player notes")
PY

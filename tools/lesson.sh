#!/bin/sh
# Add one lesson to the pitfall file for its area, in the house style: a bold title, what happened, what to do instead.
# Used by the post-merge retrospective (docs/workflow/retro.md). Run from the repo root, on the PR's own branch.
#
#   sh tools/lesson.sh <area> "<title>" "<what happened>" "<do instead>"
#   sh tools/lesson.sh worldgen "Digest after a speed change" "Bench passed but the world changed." "Compare digests for seeds 7, 2026, 1."
#
# Areas are the table in CLAUDE.md. Each is one docs/pitfalls/ file. It never writes CLAUDE.md: a rule is moved there by
# hand, only after it broke two PRs. It appends one line and prints where it went. Review the diff before you commit.
#
# Once a file passes 8000 bytes it stops only adding: merge or replace a line.
#   REPLACE="<start of an old title>" sh tools/lesson.sh ...   removes that one lesson and adds the new one

set -eu

if [ "$#" -ne 4 ]; then
  echo "usage: $0 <area> \"<title>\" \"<what happened>\" \"<do instead>\"" >&2
  exit 2
fi

area=$1
title=$2
happened=$3
instead=$4

case "$area" in
  build) file=docs/pitfalls/build-and-run.md ;;
  timing) file=docs/pitfalls/timing.md ;;
  captures) file=docs/pitfalls/captures.md ;;
  scripts) file=docs/pitfalls/input-scripts.md ;;
  ui) file=docs/pitfalls/menus.md ;;
  look) file=docs/pitfalls/look-and-rendering.md ;;
  loop) file=docs/pitfalls/app-loop.md ;;
  engine) file=docs/pitfalls/engine-world-lod-player.md ;;
  worldgen) file=docs/pitfalls/worldgen.md ;;
  items) file=docs/pitfalls/items-and-recipes.md ;;
  launcher) file=docs/pitfalls/launcher.md ;;
  code | repo) file=docs/pitfalls/prs-and-ci.md ;;
  *)
    echo "unknown area '$area': use build, timing, captures, scripts, ui, look, loop, engine, worldgen, items, launcher or repo" >&2
    exit 2
    ;;
esac

if [ -z "$title" ] || [ -z "$happened" ] || [ -z "$instead" ]; then
  echo "title, what happened and do-instead must all be non-empty" >&2
  exit 2
fi

# Keep it one line: the PITFALLS style is short, and a long lesson belongs in a decision file.
line="- **$title.** $happened Instead: $instead"
line=$(printf '%s' "$line" | tr '\n' ' ')

if [ "${#line}" -gt 400 ]; then
  echo "lesson is ${#line} characters; keep it under 400, or write a decision file" >&2
  exit 2
fi

old=""
if [ -n "${REPLACE:-}" ]; then
  old=$(P="- **$REPLACE" awk 'index($0, ENVIRON["P"]) == 1 { print FNR }' "$file")
  if [ -z "$old" ] || [ "$(printf '%s\n' "$old" | wc -l)" -ne 1 ]; then
    echo "REPLACE must match the start of exactly one lesson title in $file" >&2
    exit 2
  fi
fi

# Near-copy check: compare the words of the title and what happened with every lesson already written. Words are cut to
# five letters so "swinging" matches "swing". Four or more shared words that make up 40% of the shorter side is a match.
if [ "${LESSON_NEW:-}" != 1 ]; then
  near=$(NEW="$title $happened" SKIP="$file:$old:" awk '
    function words(text, out,   n, i, w, parts) {
      split("", out)
      n = split(tolower(text), parts, /[^a-z0-9]+/)
      for (i = 1; i <= n; i++) {
        w = substr(parts[i], 1, 5)
        if (length(w) >= 4 && !(w in stop)) out[w] = 1
      }
    }
    function size(a,   k, n) { for (k in a) n++; return n + 0 }
    BEGIN {
      split("that this with from when then they them their there which what were have been only into over after before instead would could should also does just same than every", s, " ")
      for (i in s) stop[substr(s[i], 1, 5)] = 1
      words(ENVIRON["NEW"], new)
    }
    /^- \*\*/ {
      old_text = $0
      sub(/ Instead:.*/, "", old_text)
      words(old_text, old)
      shared = 0
      for (k in new) if (k in old) shared++
      small = size(new) < size(old) ? size(new) : size(old)
      at = FILENAME ":" FNR ":"
      if (shared >= 4 && shared >= 0.4 * small && at != ENVIRON["SKIP"]) print at " " $0
    }
  ' docs/pitfalls/*.md)
  if [ -n "$near" ]; then
    echo "not added: this looks like a lesson already written:" >&2
    printf '%s\n' "$near" >&2
    echo "Same trap: edit that line; it has now bitten twice, so see docs/workflow/retro.md (make it a check or move it to CLAUDE.md)." >&2
    echo "Different trap: run again with LESSON_NEW=1 in front." >&2
    exit 3
  fi
fi

# Past 8000 bytes a file may not just grow: the new line has to replace one, or lines have to be merged first.
# tools/check_drift.sh fails at 9000.
tmp=$(mktemp "${TMPDIR:-/tmp}/lesson.XXXXXX")
trap 'rm -f "$tmp"' EXIT INT TERM
if [ -n "$old" ]; then sed "${old}d" "$file" >"$tmp"; else cat "$file" >"$tmp"; fi
printf '%s\n' "$line" >>"$tmp"
size=$(tr -d '\r' <"$tmp" | wc -c)
was=$(tr -d '\r' <"$file" | wc -c)

if [ "$size" -gt 8000 ] && { [ -z "$old" ] || { [ "$size" -gt 9000 ] && [ "$size" -ge "$was" ]; }; }; then
  echo "not added: $file would be $size bytes. Past 8000, do not add a line; make room in this file:" >&2
  grep -o '^- \*\*[^*]*\*\*' "$file" >&2
  echo "Either replace one (REPLACE=\"<start of its title>\" in front of this command), or merge lines by hand" >&2
  echo "and run again. Drop any a test or check now catches. See docs/workflow/retro.md." >&2
  exit 4
fi

cat "$tmp" >"$file"

echo "added to $file: $title ($size bytes)"

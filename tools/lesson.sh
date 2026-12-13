#!/bin/sh
# Add one lesson to the pitfall file for its area, in the house style: a bold title, what happened, what to do instead.
# Used by the post-merge retrospective (docs/workflow/retro.md). Run from the repo root, on the PR's own branch.
#
#   sh tools/lesson.sh <area> "<title>" "<what happened>" "<do instead>"
#   sh tools/lesson.sh worldgen "Digest after a speed change" "Bench passed but the world changed." "Compare digests for seeds 7, 2026, 1."
#
# Areas: build, worldgen, engine, look, ui, items, repo (code is the same as repo). Each is a docs/pitfalls/ file.
# It never writes PITFALLS.md: that core is edited by hand, only to promote a rule broken in two PRs (retro question 4).
# It appends one line and prints where it went. Review the diff before you commit.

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
  worldgen) file=docs/pitfalls/worldgen.md ;;
  engine) file=docs/pitfalls/engine-world-lod-player.md ;;
  look) file=docs/pitfalls/look-and-rendering.md ;;
  items) file=docs/pitfalls/items-and-recipes.md ;;
  ui) file=docs/pitfalls/menus-and-input.md ;;
  code | repo) file=docs/pitfalls/prs-and-ci.md ;;
  *)
    echo "unknown area '$area': use build, worldgen, engine, look, ui, items, code or repo" >&2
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

printf '\n%s\n' "$line" >>"$file"

echo "added to $file: $title"

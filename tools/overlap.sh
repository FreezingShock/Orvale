#!/bin/sh
# List open pull requests that touch a file this branch touches, committed or not. Run it from the repo root before
# you edit a shared file and again before you push. Needs gh. Pass file names to ask about files you have not edited.
#
#   sh tools/overlap.sh [file ...]

set -eu
repo=FreezingShock/Orvale
branch=$(git rev-parse --abbrev-ref HEAD)

if [ "$#" -gt 0 ]; then
  mine=$(printf '%s\n' "$@")
else
  git fetch -q origin main
  mine=$( { git diff --name-only origin/main...HEAD; git status --porcelain | cut -c4-; } | sort -u)
fi
if [ -z "$mine" ]; then
  echo "overlap: no changed files; name the files you plan to edit"
  exit 0
fi

found=0
# A list first, not a pipe into the loop, so a failed lookup stops the script instead of reading as "no overlap".
open=$(gh api "repos/$repo/pulls?state=open&per_page=100" --jq '.[] | select(.head.ref != "'"$branch"'") | .number')
for n in $open; do
  theirs=$(gh api "repos/$repo/pulls/$n/files?per_page=100" --jq '.[].filename')
  both=$(printf '%s\n' "$theirs" | grep -xF -e "$mine" || true)
  if [ -n "$both" ]; then
    found=1
    echo "#$n also touches:"
    printf '%s\n' "$both" | sed 's/^/  /'
  fi
done
[ "$found" -eq 1 ] || echo "overlap: no open PR touches these files"

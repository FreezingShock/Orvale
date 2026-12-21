#!/bin/sh
# A pull request that changes code must add (or edit) a session log with a "## Lessons" section that has at least one
# "- " line: a lesson, or "- none: <why>". This is what keeps CLAUDE.md and the pitfall files growing. CI runs it.
#
#   sh tools/check_lessons.sh [base]     base defaults to origin/main; CI passes HEAD^1 (the PR's merge base commit)
#
# Logs dated before 22 Dec 2026 are accepted as they are, so work already in flight is not stopped.

set -eu
base=${1:-origin/main}
changed=$(git diff --name-only "$base...HEAD")

echo "$changed" | grep -qE '^(crates|tools|scripts|\.github)/' || {
  echo "lesson check: no code changed"
  exit 0
}

for f in $(echo "$changed" | grep -E '^memory/sessions/[^/]+\.md$' || true); do
  [ -f "$f" ] || continue
  day=$(basename "$f" | cut -c1-10)
  if [ "$(printf '%s\n' "$day" 2026-12-22 | sort | head -n 1)" = "$day" ] && [ "$day" != 2026-12-22 ]; then
    echo "lesson check: ok ($f, dated before the rule)"
    exit 0
  fi
  if tr -d '\r' <"$f" | awk '/^## /{on = ($0 ~ /^## Lessons/)} on && /^- ./{found = 1} END{exit !found}'; then
    echo "lesson check: ok ($f)"
    exit 0
  fi
done

echo "lesson check: FAILED. This PR changes code but no session log in it has a Lessons section."
echo "Add to memory/sessions/<YYYY-MM-DD>-<slug>.md:"
echo "  ## Lessons"
echo "  - <title of the line you added with tools/lesson.sh, or the doc you fixed>   (or: - none: <why>)"
exit 1

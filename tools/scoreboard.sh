#!/bin/sh
# Print one row of the workflow scoreboard: the numbers that show whether the workflow is getting cheaper and better.
# Run it on a clean checkout of main after a release or a batch of merges, then paste the row into
# docs/workflow/scoreboard.md (the retrospective does this). Every number is measured here, not estimated, except
# where the row says so. Plain sh with wc, grep and find, so it runs on Linux, the Mac and Git Bash.
#
#   sh tools/scoreboard.sh                 print a row (header with --header)
#   sh tools/scoreboard.sh --header        print the table header and separator

if [ "${1:-}" = "--header" ]; then
  echo "| Date | main | Start bytes | Start files | Drift problems (baseline) | Decisions without Status | Lesson lines | Pattern rows | Session logs | core-tests s (last green main) |"
  echo "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |"
  exit 0
fi

date=$(date -u +%Y-%m-%d)
sha=$(git rev-parse --short HEAD 2>/dev/null || echo unknown)

start_files="CLAUDE.md docs/INDEX.md PITFALLS.md docs/WORKFLOW.md"
bytes=$(cat $start_files 2>/dev/null | wc -c | tr -d ' ')

drift=$(wc -l <docs/workflow/drift-baseline.txt 2>/dev/null | tr -d ' ')
nostatus=$(find memory/decisions -name '*.md' | while read -r f; do grep -q '^Status:' "$f" || echo "$f"; done | wc -l | tr -d ' ')
lessons=$(grep -h 'Instead:' PITFALLS.md docs/pitfalls/*.md 2>/dev/null | wc -l | tr -d ' ')
patterns=$(grep -c '^| ' docs/kb/PATTERNS.md 2>/dev/null | tr -d ' ')
sessions=$(find memory/sessions -maxdepth 1 -name '*.md' | wc -l | tr -d ' ')

# CI time: how long the core-tests job took on the last green run of main. Needs gh; n/a without it.
run=$(gh api "repos/FreezingShock/Orvale/actions/workflows/ci.yml/runs?branch=main&status=success&per_page=1" --jq '.workflow_runs[0].id' 2>/dev/null)
ci=n/a
if [ -n "${run:-}" ]; then
  ci=$(gh api "repos/FreezingShock/Orvale/actions/runs/$run/jobs" \
    --jq '.jobs[] | select(.name=="core-tests") | ((.completed_at|fromdateiso8601) - (.started_at|fromdateiso8601))' 2>/dev/null)
  [ -n "$ci" ] || ci=n/a
fi

echo "| $date | $sha | $bytes | 4 | $drift | $nostatus | $lessons | $patterns | $sessions | $ci |"

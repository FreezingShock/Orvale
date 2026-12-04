#!/bin/sh
# List the decision or session logs, one line each, so a thread can find the few that touch its area
# without opening every file.
#
#   tools/memory_index.sh decisions [keyword]   file | status | title
#   tools/memory_index.sh sessions  [keyword]   file | title   (newest first, archive included)
#
# A keyword matches the file name or any line in the file, ignoring case. Run it from the repo root.
# Plain sh with grep, sed, awk and sort, so it runs on a Mac, on Linux and in Git Bash on the PC.
# On the PC in PowerShell, the same search is: Select-String -Path memory\decisions\*.md -Pattern <keyword> -List

set -eu

kind=${1:-}
keyword=${2:-}

case "$kind" in
  decisions) dir=memory/decisions ;;
  sessions) dir=memory/sessions ;;
  *)
    echo "usage: $0 decisions|sessions [keyword]" >&2
    exit 2
    ;;
esac

if [ "$kind" = decisions ]; then
  # Oldest first: the file names start with the date.
  files=$(find "$dir" -name '*.md' | awk -F/ '{print $NF "\t" $0}' | sort | cut -f2-)
else
  # Newest first, the archive folder included. Sort on the file name, not the whole path.
  files=$(find "$dir" -name '*.md' | awk -F/ '{print $NF "\t" $0}' | sort -r | cut -f2-)
fi

for f in $files; do
  if [ -n "$keyword" ]; then
    if ! printf '%s\n' "$f" | grep -qi -- "$keyword" && ! grep -qi -- "$keyword" "$f"; then
      continue
    fi
  fi
  title=$(grep -m1 '^# ' "$f" | sed 's/^# //')
  [ -n "$title" ] || title="(no title)"
  if [ "$kind" = decisions ]; then
    # The status is on the first few lines: "Status: Decided" or a bold word such as **Planned**.
    status=$(head -n 8 "$f" | grep -oE 'Decided|Planned|Temporary|Superseded|Measured|Revised|Not decided here' | head -n 1 || true)
    [ -n "$status" ] || status="-"
    printf '%-64s %-12s %s\n' "$f" "$status" "$title"
  else
    printf '%-80s %s\n' "$f" "$title"
  fi
done

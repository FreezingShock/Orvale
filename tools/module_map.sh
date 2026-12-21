#!/bin/sh
# List every Rust file with the first line of its //! header, so the map of the code cannot go stale.
# Run from the repo root.
#
#   sh tools/module_map.sh            every file
#   sh tools/module_map.sh <word>     files whose path or header matches, ignoring case

word=${1:-}

git ls-files 'crates/*.rs' | xargs awk '
  FNR == 1 { if (file != "" && !done) print file ": (no header)"; file = FILENAME; done = 0 }
  !done && /^\/\/!/ { text = $0; sub(/^\/\/![ ]*/, "", text); print FILENAME ": " text; done = 1 }
  END { if (file != "" && !done) print file ": (no header)" }
' | if [ -n "$word" ]; then grep -i -- "$word"; else cat; fi

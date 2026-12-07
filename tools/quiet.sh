#!/bin/sh
# Run a build or test command with its full output kept in a log file, and print only a short summary.
# A passing run costs one line. A failing run prints the error lines and the last 30 lines of the log.
#
#   tools/quiet.sh <label> <command> [args...]
#   tools/quiet.sh test-core cargo test --release -p terrane_core
#
# The exit code is the command's own, so CI and shell `&&` chains still stop on failure.
# The full log stays in ${TMPDIR:-/tmp}/orvale-<label>.log: read it with grep, not in full.
# POSIX sh, so it runs in Git Bash on the PC, and on the Mac and Linux.

set -u

if [ "$#" -lt 2 ]; then
  echo "usage: $0 <label> <command> [args...]" >&2
  exit 2
fi

label=$1
shift
safe=$(printf '%s' "$label" | tr -c 'A-Za-z0-9._-' '_')
log="${TMPDIR:-/tmp}/orvale-$safe.log"

"$@" >"$log" 2>&1
status=$?

warnings=$(grep -c '^warning' "$log" 2>/dev/null || true)

if [ "$status" -eq 0 ]; then
  echo "ok $label ($warnings warnings, log $log)"
  # Test binaries print one "test result" line each. Show them, so a pass still says how many tests ran.
  grep '^test result' "$log" 2>/dev/null | head -n 10
else
  echo "FAILED $label (exit $status, log $log)"
  echo "--- error lines:"
  grep -E '^error|panicked|FAILED|^failures:|^---- ' "$log" 2>/dev/null | head -n 40
  echo "--- last 30 lines:"
  tail -n 30 "$log"
fi

exit "$status"

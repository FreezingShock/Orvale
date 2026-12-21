#!/bin/sh
# Catch drift in the repo's own docs and code conventions: a doc that names a file that moved, a second tooltip
# painter beside the shared one, the old name of the Orvale look in new text, a decision file with no Status line, a doc
# missing from its folder's index, a committed save or cache file, and a start file that has grown past its budget.
#
#   sh tools/check_drift.sh                 list every problem, exit 0
#   sh tools/check_drift.sh --strict        exit 1 on any problem not in docs/workflow/drift-baseline.txt (CI runs this)
#   sh tools/check_drift.sh --baseline      print the current problem list, to save as the baseline
#
# This is a ratchet. The baseline holds the problems that existed when the check was added. Fixing one means
# deleting its line from the baseline. A new problem fails --strict. Plain sh with grep, sed and find, so it runs on
# Linux, the Mac and Git Bash. Run from the repo root.

mode=${1:-}
baseline=docs/workflow/drift-baseline.txt
problems=$(mktemp "${TMPDIR:-/tmp}/drift.XXXXXX")
trap 'rm -f "$problems"' EXIT INT TERM

# Does a path named in a doc exist? Relative names (app/mod.rs) are tried under the crate source folders and the docs
# folders too, because the docs often drop the crate prefix.
path_exists() {
  [ -e "$1" ] && return 0
  for base in crates/*/src crates/* crates/*/tests docs docs/kb docs/kb/*; do
    [ -e "$base/$1" ] && return 0
  done
  return 1
}

# 1. Backticked repo paths in the docs. Globs, placeholders, variables and URLs are skipped.
for doc in CLAUDE.md PITFALLS.md docs/INDEX.md docs/WORKFLOW.md docs/workflow/*.md docs/pitfalls/*.md docs/kb/*.md docs/kb/*/*.md; do
  [ -f "$doc" ] || continue
  grep -o '`[A-Za-z0-9_./-]*/[A-Za-z0-9_.-]*`' "$doc" 2>/dev/null | tr -d '`' | sort -u | while read -r p; do
    case "$p" in
      */|http*|*origin/*|/*|*...*|FreezingShock/*|target/*|captures/*) continue ;;
    esac
    path_exists "$p" || echo "missing-path $doc: $p" >>"$problems"
  done
done

# 2. A second tooltip painter. The shared toolkit is menu/tooltip.rs with menu/plate.rs.
grep -rn --include=*.rs -E 'fn (tooltip|[a-z_]*_tooltip|tooltip_[a-z_]*)[[:space:]]*\(' crates 2>/dev/null \
  | grep -v 'menu/tooltip.rs' | grep -v 'menu/plate.rs' \
  | sed -E 's/^([^:]*):[0-9]+:.*fn ([a-z_]*)[[:space:]]*\(.*/painter \1:\2/' \
  | sort -u >>"$problems"

# 3. The old name of the Orvale look, in files that name it.
# A line that names the old name as history ("formerly", "renamed from") is allowed. Audits are exempt: an audit
# records what was found on its date.
grep -rn --include=*.rs --include=*.md --include=*.wgsl 'Farcairn' crates docs CLAUDE.md PITFALLS.md brand 2>/dev/null \
  | grep -vi 'formerly\|renamed from\|was called' | grep -v '^docs/audits/' | cut -d: -f1 \
  | sort -u | sed 's/^/farcairn /' >>"$problems"

# 4. Decision files need a Status line.
for d in $(find memory/decisions -name '*.md' 2>/dev/null); do
  grep -q '^Status:' "$d" || echo "no-status $d" >>"$problems"
done

# 5. Every doc is listed in its folder's index, so an index cannot silently fall behind.
for f in docs/*.md docs/*/*.md docs/kb/*/*.md; do
  [ -f "$f" ] || continue
  case $f in
    docs/INDEX.md | docs/*/README.md | docs/*/INDEX.md) continue ;;
    docs/kb/*/*) idx=docs/kb/INDEX.md ;;
    docs/pitfalls/*) idx=PITFALLS.md ;;
    docs/*/*) idx=${f%/*}/README.md; [ -f "$idx" ] || idx=${f%/*}/INDEX.md ;;
    *) idx=docs/INDEX.md ;;
  esac
  grep -qF "${f##*/}" "$idx" 2>/dev/null || echo "unlisted-doc $f: add it to $idx" >>"$problems"
done

# 6. Saves, map dumps and caches do not belong in a public repo.
git ls-files 2>/dev/null | grep -E '\.(ppm|trn|pyc)$|^saves?/|(^|/)__pycache__/|(^|/)(\.DS_Store$|\._)' \
  | sed 's/^/junk-file /' >>"$problems"

# 7. Files every thread reads stay small. Over budget means condense, not raise the number.
for pair in CLAUDE.md:6000 PITFALLS.md:8200 docs/INDEX.md:5000 docs/WORKFLOW.md:5000 docs/pitfalls/*.md:18000; do
  file=${pair%:*}
  budget=${pair##*:}
  for f in $file; do
    [ -f "$f" ] || continue
    [ "$(tr -d '\r' <"$f" | wc -c)" -le "$budget" ] || echo "over-budget $f: condense it below $budget bytes" >>"$problems"
  done
done

sort -u "$problems" -o "$problems"

if [ "$mode" = "--baseline" ]; then
  cat "$problems"
  exit 0
fi

count=$(wc -l <"$problems" | tr -d ' ')
if [ "$count" -eq 0 ]; then
  echo "drift check: clean"
  exit 0
fi

if [ "$mode" = "--strict" ]; then
  new=$(mktemp "${TMPDIR:-/tmp}/drift-new.XXXXXX")
  grep -vxF -f "$baseline" "$problems" >"$new" 2>/dev/null
  fresh=$(wc -l <"$new" | tr -d ' ')
  if [ "$fresh" -gt 0 ]; then
    echo "drift check: $fresh new problem(s), not in $baseline:"
    sed 's/^/  /' "$new"
    echo "Fix them, or (for a reviewed exception) add the line to the baseline."
    rm -f "$new"
    exit 1
  fi
  rm -f "$new"
  echo "drift check: no new problems ($count known, in $baseline)"
  exit 0
fi

echo "drift check: $count problem(s)"
sed 's/^/  /' "$problems"
exit 0

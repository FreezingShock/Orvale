#!/bin/sh
# Lists Rust files that are unformatted now but were not at a base commit (default: origin/main), and fails if any.
# Usage: sh tools/fmt_new.sh [base]. Never rewrites a file.
set -eu
base=${1:-origin/main}
root=$(git rev-parse --show-toplevel)
tmp=$(mktemp -d)
trap 'git -C "$root" worktree remove --force "$tmp/base" >/dev/null 2>&1 || true; rm -rf "$tmp"' EXIT

# Unformatted files under $1, as sorted paths relative to it. rustfmt exits 1 when it finds any.
unformatted() {
    (
        cd "$1"
        here=$(pwd -P)
        status=0
        out=$(cargo fmt --all -- --check -l 2>"$tmp/err") || status=$?
        if [ "$status" -ne 0 ] && [ -z "$out" ]; then
            cat "$tmp/err" >&2
            exit 1
        fi
        printf '%s\n' "$out" | sed "s|^$here/||" | sed '/^$/d' | sort
    )
}

git -C "$root" worktree add --quiet --detach "$tmp/base" "$base"
unformatted "$tmp/base" >"$tmp/before"
unformatted "$root" >"$tmp/after"
new=$(comm -13 "$tmp/before" "$tmp/after")
if [ -n "$new" ]; then
    echo "Newly unformatted (run rustfmt on these files only):"
    echo "$new"
    exit 1
fi
echo "No newly unformatted files."

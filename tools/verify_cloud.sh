#!/usr/bin/env bash
# Cloud half of the audit verification plan (docs/audits/VERIFY_PLAN_2026-12-11.md). Runs on the 4-core Linux box,
# needs no GPU. Writes key=value lines to <out>/summary.txt so two runs (main and a branch, or a toggle off and on)
# can be compared with --compare.
#
#   tools/verify_cloud.sh [steps] [--out DIR] [VAR=VALUE ...]
#   tools/verify_cloud.sh --compare A/summary.txt B/summary.txt
#
# Steps (default: digest tests lint bench):
#   --digest     world digests, seeds 7, 2026, 1 (about 20 s)
#   --tests      cargo test, terrane_core, orvale_core, terrane_app: passed and failed counts
#   --lint       compiler warnings (whole workspace, rebuilt), clippy on terrane_core, drift check, boundary guard
#   --bench      bench 7: quads by leaf quality and the shipped build order time; parbench 7 on 1 and 4 threads
#   --callgrind  valgrind callgrind of bench 7: total Ir and the inclusive share of the hot functions (about 20 min)
#   --app        headless scripted runs (Xvfb + lavapipe): stream scripts, creative menu, seed switch; PASS and FAIL
#   --captures   headless captures of the look presets, saved under <out>/captures for a picture diff
#   --all        every step above
# VAR=VALUE pairs are exported before anything runs, for toggle A/B runs (TERRANE_RING_FROM_CACHE=1).
# VERIFY_SCRIPTS="stream_checks creative_menu" limits --app to those scripts (docs/workflow/input-scripts/<name>.input).
#
# Copy this script elsewhere before editing it during a run: bash reads a running script as it goes.
# Timings from this box are noisy and only compare with runs on the same box. Instruction counts (callgrind) are
# repeatable to about 0.1%. Lavapipe frames say nothing about GPU cost. See the plan for thresholds.
set -u

steps=""
out=""
while [ $# -gt 0 ]; do
    case "$1" in
        --compare)
            shift
            a=$1
            b=$2
            echo "key | A | B | change"
            join -t= -a1 -a2 -e '-' -o 0,1.2,2.2 <(sort "$a") <(sort "$b") | while IFS='=' read -r k va vb; do
                if [ "$va" = "$vb" ]; then
                    continue
                fi
                if printf '%s\n%s\n' "$va" "$vb" | grep -qvE '^-?[0-9]+(\.[0-9]+)?$'; then
                    echo "$k | $va | $vb | differs"
                else
                    awk -v k="$k" -v a="$va" -v b="$vb" 'BEGIN { c = (a == 0) ? 0 : 100 * (b - a) / a; printf "%s | %s | %s | %+.2f%%\n", k, a, b, c }'
                fi
            done
            exit 0
            ;;
        --out) out=$2; shift ;;
        --all) steps="digest tests lint bench callgrind app captures" ;;
        --*) steps="$steps ${1#--}" ;;
        *=*) export "${1?}" ;;
        *) echo "unknown argument: $1" >&2; exit 2 ;;
    esac
    shift
done
[ -n "$steps" ] || steps="digest tests lint bench"
root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
commit=$(git rev-parse --short HEAD)
out=${out:-target/verify/$commit}
mkdir -p "$out"
out=$(cd "$out" && pwd)
sum="$out/summary.txt"
: >"$sum"
put() { echo "$1=$2" >>"$sum"; echo "  $1=$2"; }
log() { echo "== $*"; }

put commit "$commit"
put cores "$(nproc)"
put rustc "$(rustc --version | cut -d' ' -f2)"
put toggles "$(env | grep -E '^TERRANE_' | sort | tr '\n' ' ' | sed 's/ $//')"

# Matching lines in a file, 0 when the file is missing (grep -c alone prints 0 and fails, which doubles a fallback).
count() { [ -f "$2" ] || { echo 0; return; }; grep -cE "$1" "$2" || true; }
has() { case " $steps " in *" $1 "*) return 0 ;; *) return 1 ;; esac; }

if has digest; then
    log digest
    cargo run --release -q -p orvale_core --bin digest >"$out/digest.txt" 2>&1
    while read -r _ s h; do put "digest_${s%:}" "$h"; done < <(grep '^seed ' "$out/digest.txt")
fi

if has tests; then
    for c in terrane_core orvale_core terrane_app; do
        log "tests $c"
        cargo test --release -p "$c" >"$out/test_$c.txt" 2>&1
        put "tests_${c}_exit" $?
        put "tests_${c}_passed" "$(grep -oE '[0-9]+ passed' "$out/test_$c.txt" | awk '{s += $1} END {print s + 0}')"
        put "tests_${c}_failed" "$(grep -oE '[0-9]+ failed' "$out/test_$c.txt" | awk '{s += $1} END {print s + 0}')"
        put "tests_${c}_ignored" "$(grep -oE '[0-9]+ ignored' "$out/test_$c.txt" | awk '{s += $1} END {print s + 0}')"
    done
fi

if has lint; then
    log "warnings (touches every crate root so each crate recompiles)"
    find crates -path '*/src/lib.rs' -o -path '*/src/main.rs' | xargs touch
    cargo check --workspace --all-targets --message-format short >"$out/check.txt" 2>&1
    # One line per distinct warning (file:line:col: warning: text); a warning seen by two targets counts once.
    put warnings "$(grep -E '^[^ ]+:[0-9]+:[0-9]+: warning' "$out/check.txt" | sort -u | wc -l)"
    put check_errors "$(count '^[^ ]+:[0-9]+:[0-9]+: error' "$out/check.txt")"
    log clippy terrane_core
    touch crates/terrane_core/src/lib.rs
    cargo clippy --release -p terrane_core --all-targets --message-format short >"$out/clippy.txt" 2>&1
    put clippy_core "$(grep -E '^[^ ]+:[0-9]+:[0-9]+: warning' "$out/clippy.txt" | sort -u | wc -l)"
    log drift
    sh tools/check_drift.sh >"$out/drift.txt" 2>&1
    put drift_problems "$(grep -m1 -oE '[0-9]+ problem' "$out/drift.txt" | grep -oE '[0-9]+' || echo 0)"
    sh tools/check_drift.sh --strict >/dev/null 2>&1
    put drift_strict_exit $?
    log fmt
    cargo fmt --all -- --check >"$out/fmt.txt" 2>&1
    put fmt_exit $?
fi

if has bench; then
    log "bench 7"
    cargo run --release -q -p terrane_core --bin bench 7 >"$out/bench.txt" 2>&1
    q=$(grep '^quads by leaf quality' "$out/bench.txt")
    put quads_fast "$(echo "$q" | sed -E 's/.*fast ([0-9]+).*/\1/')"
    put quads_balanced "$(echo "$q" | sed -E 's/.*balanced ([0-9]+).*/\1/')"
    put quads_fancy "$(echo "$q" | sed -E 's/.*fancy ([0-9]+).*/\1/')"
    put bench_order_all_s "$(grep -E '^near zone [0-9]+, then coarse' "$out/bench.txt" | tail -1 | awk '{print $NF}')"
    log "parbench 7 on 1 and 4 threads"
    cargo run --release -q -p terrane_core --bin parbench 7 1,4 >"$out/parbench.txt" 2>&1
    put parbench_exit $?
    while read -r n t cold warm; do
        put "parbench_t${n}_total_s" "$t"
        put "parbench_t${n}_cold_s" "$cold"
        put "parbench_t${n}_warm_s" "$warm"
    done < <(grep -E '^threads ' "$out/parbench.txt" | awk '{ for (i = 1; i <= NF; i++) { if ($i == "total") t = $(i + 1); if ($i == "cold") c = $(i + 1); if ($i == "warm") w = $(i + 1) } print $2, t, c, w }')
fi

if has callgrind; then
    log "callgrind bench 7 (about 20 minutes)"
    cargo build --release -q -p terrane_core --bin bench
    valgrind --tool=callgrind --callgrind-out-file="$out/callgrind.out" target/release/bench 7 >"$out/callgrind_bench.txt" 2>"$out/callgrind_log.txt"
    callgrind_annotate --inclusive=yes "$out/callgrind.out" 2>/dev/null >"$out/callgrind_incl.txt"
    total=$(grep -m1 -E 'PROGRAM TOTALS' "$out/callgrind_incl.txt" | awk '{gsub(",", "", $1); print $1}')
    put ir_total "$total"
    for f in 'Generator::columns' 'Terrain::shape' 'mesh_from' 'mesh_padded_core' 'landform::river' 'near_ocean' 'tree::clump' 'memset'; do
        ir=$(grep -F "$f" "$out/callgrind_incl.txt" | head -1 | awk '{gsub(",", "", $1); print $1}')
        key=$(echo "$f" | sed 's/.*:://')
        put "ir_$key" "${ir:-0}"
    done
fi

app_env() {
    # Headless, software Vulkan, a private settings folder with cheats on (scripts never touch a real settings file).
    export WGPU_BACKEND=vulkan
    export XDG_CONFIG_HOME="$out/xdg"
    export ORVALE_CONFIG_DIR="$out/xdg/orvale"
    mkdir -p "$ORVALE_CONFIG_DIR"
    [ -f "$ORVALE_CONFIG_DIR/settings.txt" ] || echo 'cheats = true' >"$ORVALE_CONFIG_DIR/settings.txt"
}

if has app || has captures; then
    log "build the game"
    cargo build --release -q -p orvale_game || { put app_build_exit 1; exit 1; }
    app="$root/target/release/terrane_app"
fi

if has app; then
    app_env
    for s in ${VERIFY_SCRIPTS:-stream_checks stream_teleport stream_fast_flight stream_fly_up stream_walk_far creative_menu seed_switch_spam launch_smoke}; do
        log "script $s"
        d="$out/app/$s"
        mkdir -p "$d"
        (cd "$d" && TERRANE_INPUT="$root/docs/workflow/input-scripts/$s.input" TERRANE_INPUT_OUT="$d" \
            TERRANE_STREAM_LOG=1 TERRANE_LOAD_LOG=1 TERRANE_CHUNK_LOG="$d/chunks.log" \
            timeout 600 xvfb-run -a -s "-screen 0 1280x720x24" sh -c "'$app' 7 >'$d/stdout.txt' 2>'$d/stderr.txt'")
        put "app_${s}_exit" $?
        put "app_${s}_pass" "$(count '^PASS' "$d/report.txt")"
        # wait_settled failures on lavapipe are often slowness, not bugs: count them apart from the rest.
        put "app_${s}_fail_settle" "$(count '^FAIL wait_(settled|near)' "$d/report.txt")"
        put "app_${s}_fail_other" "$(($(count '^FAIL' "$d/report.txt") - $(count '^FAIL wait_(settled|near)' "$d/report.txt")))"
        put "app_${s}_holes_max" "$(grep -oE 'holes [0-9]+ or fewer \(got [0-9]+\)' "$d/report.txt" 2>/dev/null | grep -oE 'got [0-9]+' | awk '{if ($2 > m) m = $2} END {print m + 0}')"
        put "app_${s}_near_ms" "$(grep -m1 -oE 'load near_done t=[0-9]+' "$d/stderr.txt" | grep -oE '[0-9]+$' || echo -)"
        put "app_${s}_all_ms" "$(grep -m1 -oE 'load all_done t=[0-9]+' "$d/stderr.txt" | grep -oE '[0-9]+$' || echo -)"
    done
fi

if has captures; then
    app_env
    presets='spawn,plaza,far_view,shadow_close,ring_water,forest_edge,forest_edge_wide,leaves,leaves_close,shore_band,terraces,desert_far,pause,hud_creative'
    log "captures $presets"
    d="$out/captures"
    mkdir -p "$d"
    (cd "$d" && TERRANE_CAPTURE="preset:$presets" TERRANE_CAPTURE_SIZE=1280x720 \
        timeout 900 xvfb-run -a -s "-screen 0 1280x720x24" sh -c "'$app' 7 >stdout.txt 2>stderr.txt")
    put captures_exit $?
    put captures_count "$(find "$d" -name '*.png' | wc -l)"
fi

echo "summary: $sum"

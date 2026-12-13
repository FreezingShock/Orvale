# 2026-12-11: audit verification plan and the cloud half of it

Thread "Run the full project audit". Nathan (11 Dec, 17:16 UTC): keep working in the cloud, and plan every benchmark
and test that shows whether the audit fixes helped, broke nothing and made nothing worse. PC and Mac unavailable.

## Made

- `docs/audits/VERIFY_PLAN_2026-12-11.md`: machines and what each can prove, noise and pass rules, reference numbers,
  a fix-by-fix table (done, open and planned fixes, each with its proof test and pass line), the no-regression set,
  the PC batch (the queued PC job folded in: stream scripts, leaf A/B, creative menu, shore ring load A/B, GPU check)
  as PowerShell functions, and the cloud results.
- `tools/verify_cloud.sh`: one command for the cloud half. Digests, test counts, warnings, clippy, drift, fmt, quads,
  parbench, callgrind, headless scripts and captures, into `target/verify/<commit>/summary.txt`; `--compare A B`.
  Listed in `docs/REFERENCE.md`.
- Cloud results added to `AUDIT_CHUNKS_2026-12-11.md` and `AUDIT_RENDER_2026-12-11.md`.
- Three retro lessons (`tools/lesson.sh`): a derived figure needs its own count; a counting test must assert; bench 7
  understates cache wins.

## Verified (and how)

- Main at 5500bc8 (after #1015): `cargo test --release` terrane_core 420 passed, orvale_core 804, terrane_app 317,
  0 failed. Warnings 2, clippy 1, drift strict and fmt clean. Digests unchanged.
- `TERRANE_RING_FROM_CACHE` off and on: digests equal, `parbench` faces equal on 1 and 4 threads, holes 0 in every
  headless stream script. See the plan, section 8.
- `TERRANE_INNER_DEPTH=2`: 45,398 fewer fancy quads; pictures under 1% different.
- The runner itself: every step ran on this box except `--callgrind` (the numbers in the plan come from the same
  valgrind command run by hand earlier today).

## Not verified

- Anything on a GPU: frame times, load times on 24 cores, leaf GPU cost, the creative menu cliff. The PC batch
  (plan section 7) was written for PowerShell and has not been run; expect small fixes on its first run.

## Next

- Run plan section 7 on the PC when Nathan frees it; then decide the ring toggle default and the leaf depth.
- After #975 and #993: pinned digest test, `terrain.rs:269`, the `near_ocean` fix (Nathan's yes first).

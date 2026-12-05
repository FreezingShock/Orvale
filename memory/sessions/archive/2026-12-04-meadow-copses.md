# 2026-12-04: copses in open meadow

Made
- terrain.rs, `column_with`: a `copse` field (`fbm` at 0.055, smoothstep 0.64 to 0.72). Meadow density is now
  `0.16 + 0.40 * grove + 0.15 * copse + 0.10 * rim`. Weight lowered from 0.28 after coordinator review. Copses are small clumps of close trees, not an even scatter.
- salt.rs: `COPSE = 0x5B5`.
- docs/game/TREES.md: meadow formula and a copses bullet.
- PITFALLS.md: the pale ribbon and the water dither in the spawn captures are on main, not new code. Compare
  captures against a baseline built from the same commit.
- Decision: memory/decisions/2026/2026-12-04-meadow-copses.md.

Verified (the probe and bench numbers below are from the 0.28 build unless marked)
- Final 0.15 build: probe share above 0.5 is 0.440 (before copses 0.427), mean 0.423 (before 0.400), below 0.25 0.269
  (before 0.324). `cargo test --release -p terrane_core` passes (exit 0). Auto-merge is off on the PR until the PC has looked.
- `cargo test --release -p terrane_core`: all suites pass (exit 0).
- Density probe, seed 7, meadow columns, on origin/main b1cd794 vs this branch (separate build dirs): mean 0.400 to
  0.461; above 0.5 0.427 to 0.490; below 0.25 0.324 to 0.238. The probe is temporary and not committed.
- Bench, `bench 7`, one thread, same view, two alternating rounds, baseline and change each built in their own target
  dir: level 0 0.61/0.54 vs 0.57/0.65; level 1 0.98/1.00 vs 0.93/1.02; level 2 1.21/1.21 vs 1.16/1.35; level 3
  1.74/1.98 vs 1.85/1.79; level 4 6.29/6.26 vs 6.87/6.60 (about 5 to 7 percent slower at level 4). Within the spread
  of this box, but level 4 leans slower.
- Captures (`TERRANE_CAPTURE_HOLD=15`, llvmpipe under Xvfb, compared by eye): the copses show in the meadow beside the
  forest on the left of `plants_meadow`. The middle of the meadow still looks sparse. The captures were taken on the
  #237 base, not on current main.

Not verified
- The PC GPU look. The density now reads closer to woodland over half the meadow. The PC should judge it.
- Current main (b1cd794, after #88, #239 and #241). Captures were not re-shot there.

Not done
- Tall grass and flower density (placement.rs, sprites thread).
- Village and plaza edges (village thread).

Process note
- Bench and probe runs share a Cargo target directory only with care. A worktree's build can reuse another tree's
  binary when source timestamps are older than the build. Use `CARGO_TARGET_DIR` per tree for any A/B run.

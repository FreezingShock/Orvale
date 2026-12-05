# 2026-12-04: meadow scatter and stronger grass patches

Made
- terrain.rs, `column_with`: open meadow base tree density goes from 0.12 to 0.16, so there is a scatter of lone
  trees and bushes across every open meadow, not only near woods. The grove field and the rim boost are unchanged.
- terrain.rs, grass colour: the patch factor goes from 0.45 to 0.70 (about plus or minus 8% now, up from 5%), so the
  ground reads in patches on a GPU. Fine field and litter unchanged.
- Decision: memory/decisions/2026/2026-12-04-meadow-scatter.md.

Not done (and why)
- Clustered trees, new bush-only scatter rules, and denser tall grass and flower clumps: the coordinator asked for
  these. This change only raises the base density and patch strength. Tall grass and flowers come from
  `crates/orvale/src/placement.rs`, owned by the sprites thread. That thread's measurement (grass-density-measured
  memory, main ae2f694) found meadow already about 52% planted, so thickening it works against that thread's plan.
  Routed to the coordinator, not edited here.
- Village and plaza rim: village thread owns `village.rs`. No changes there.

Verified
- `cargo test --release -p terrane_core` and `-p orvale` pass with the change (run before this write-up).
- `cargo build --release -p terrane_app` passes.
- Bench, `bench 7`, one thread, same view, run sequentially, two alternating rounds, baseline = origin/main b5250f9
  built in a separate worktree, change = this branch. ms per chunk, base vs change:
  level 0 0.52/0.54 vs 0.55/0.53; level 1 0.88/0.99 vs 1.03/0.89; level 2 1.10/1.05 vs 1.14/1.11;
  level 3 1.56/1.67 vs 1.64/1.65; level 4 5.31/5.13 vs 5.11/4.93. All inside run-to-run noise.
- Settled captures (`TERRANE_CAPTURE_HOLD=15`), both binaries built from the same commit: `far_view` and
  `plants_meadow`. The meadow gains a few lone trees and bushes and slightly stronger patches. Compared by eye only.
- Found while checking: a white ribbon across the meadow in `plants_meadow` and a dither pattern over the water and
  far hill in `far_view` are both present on the baseline too (b5250f9). Not caused by this change. An earlier
  comparison used a #214-era binary, which made them look new. Captured on llvmpipe/lavapipe under Xvfb, not the PC GPU.

Not verified
- The PC's GPU look. The patch strength (0.70) and the 0.16 scatter may need tuning there.
- `parbench` on the PC.

Next
- PC: judge the meadow patches and scatter on the RTX 3060 Ti with `far_view` and `plants_meadow`.
- Coordinator: decide whether clustered trees and the tall grass and flower density go to the sprites thread.

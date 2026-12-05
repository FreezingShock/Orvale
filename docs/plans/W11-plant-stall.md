# W11: The plant stall near crops (0.8 to 1.6 s)

Wave 3, after W03 shows the stall on the PC. Goal: find what causes the stall and fix it, or show it is not the plants.

Why: the ledger lists a 0.8 to 1.6 s stall near crops, open since 4 Dec. It is not confirmed on a GPU. Do not fix before the
PC run has shown it.

## Owns
- `crates/terrane_props/*`
- `crates/orvale/src/placement.rs` (plant placement only)

## Read first
`docs/engine/FINE_VOXELS.md`, `docs/engine/PERFORMANCE.md`, `docs/game/FOLIAGE.md`, the W03 result for the plant stall,
`placebench` in `docs/REFERENCE.md` (about 6.5 to 6.9 µs per chunk on Linux).

## Steps
1. Reproduce: `TERRANE_CAPTURE=preset:plants_meadow,plants_forest` with `TERRANE_FRAME_LOG_SETTLED` and `TERRANE_CAPTURE_HOLD`
   set. Read the frame log for frames over 100 ms and note the frame number and the preset.
2. Split the cost: turn off the plant layer (add a temporary switch in `terrane_props`, not committed) and look at the frame log
   again. If the stall stays, it is not the plants. Stop and write that in the log.
3. If it is the plants: find the function that runs on the frame of the stall (instance buffer rebuild, upload, or
   placement). Measure with `propbench` and `placebench`.
4. Fix one cause per PR, behind a toggle, and check the stall is gone on the PC before you turn the toggle on.

## Tests
- `cargo test --release -p terrane_props` (if it has tests), `cargo test --release -p orvale placement`

## Bench
`propbench`, `placebench`. Seed and core count in the log.

## Capture
`plants_meadow`, `plants_forest`, `plants_autumn`. A plant change must look the same, so compare before and after.

## Done when
The stall is either fixed and confirmed on the PC, or ruled out with the function that was checked. Both go in the log.

## Not in scope
Leaves (their own thread). Generation (W04).

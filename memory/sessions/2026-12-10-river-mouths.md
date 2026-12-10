# Session 2026-12-10: river mouths meet the sea

## Made
- Drainage nodes read `terrain::drain_height` (shore-adjusted ground) instead of `coarse_height`.
- `rivernet::sea_cap`: levels within 16 drainage steps of the sea are capped at sea + 0.1 per step; a pit beside the sea sits at sea level.
- Biome follows the final height: a sub-sea Beach column becomes Ocean in `terrain::column`.
- `tests/rivers.rs`: the sanity count is all wet columns (rivers at the coast now settle to sea level).
- Capture presets `river_mouth`, `river_mouth_close` (seed 7 seam at x 472, z -380); `mouthprobe` dev tool.

## Verified
- `mouthprobe` seam contacts (river water over sea), before to after: seed 7 31 to 20, seed 1 37 to 11, seed 5 14 to 0, seed 2026 12 to 0, seed 6 9 to 4; seeds 2, 3, 4, 8 at 0.
- `cargo test --release -p terrane_core`: all pass.
- Headless captures (lavapipe): before and after at the seam, in /mnt/project-files/river-mouth/.
- Bench `bench -- 7/1/2026`: level-4 gen 1.6 s before and after, within noise (only the tail was kept).

## Not verified
- The launcher test `graphics::tests::a_strong_pc_runs_medium_then_high_and_gets_high` fails on origin/main too; not from this change.
- No GPU run. Coastal rivers now run flat at sea level for up to 16 drainage steps; the look needs a PC check.
- Remaining mouth contacts (4 to 20 per seed) are pits and lakes that drain by another route.

## Next
- Check the coastal look on the PC. Decide whether flat river runs of about 500 blocks read right.

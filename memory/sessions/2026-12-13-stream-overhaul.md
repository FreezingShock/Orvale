# Chunk streaming and LOD overhaul: stream check, coverage masks, no reveal hold

## Made
- `terrane_app/src/stream_check.rs`: `TERRANE_STREAM_CHECK=all|names` runs the real world thread and the real pool
  (headless wgpu device, the app's receive budget) along scripted camera paths: spawn (new world, 60 s still), stand,
  fly34, fly90 (diagonal), flyup, teleport (3,200 blocks), zigzag. It samples the ground on a grid per level and counts
  holes (missing, hidden by a reveal, given away by the ring bounds), LOD lag (coarser than the rings ask for), drops of
  chunks still wanted, clear times and receive cost. Writes coverage maps (PNG), CSVs and `stream_check/report.txt`.
  `TERRANE_STREAM_VIEW`, `TERRANE_STREAM_LEAF`, `TERRANE_STREAM_DEBUG` (hole samples, mask census), `TERRANE_STREAM_AT`.
- Coverage masks (decision `2026-12-13-coverage-masks.md`): `lod::keep_masked`, `lod::octant`, `Pool::cover_mask`,
  `Pool::set_rings`, mask bits 21-29 in the instance code, read by `shader.wgsl` and `water.wgsl`. Ring bounds go out at
  once; stale chunks drop on `worker::ground_drawn`. `TERRANE_COVER=off` is the old path.
- Reveal hold off (`TERRANE_REVEAL_HOLD=on` brings it back).
- Build order follows the flight (`lod::urgency_order_ahead`, `worker::Motion`, `TERRANE_AHEAD=off` = old): distance is
  scaled by `1 - 0.5 cos` against the smoothed camera velocity (above 8 blocks/s). Stream check gained "front" counts
  (samples within 60 degrees of the travel direction).
- Tests: two in `lod.rs` (the jump test fails with plain `keep`), `worker::a_stale_chunk_goes_only_once_...`.

## Verified (and how)
- Stream check, 4-core cloud box, llvmpipe, seed 7, gen cache off. Main vs this branch:
  - view 12, fly90: holes during flight mean 11.9% (max 37.2%) -> 0.08% (max 0.2%); after stopping 7.1% for 28 s -> 0.03%.
  - view 12, spawn: complete at 45.0 s -> 40.2 s. Teleport: holes clear 48.4 s -> 32.2 s.
  - view 6: spawn 13.0 s -> 9.2 s; fly90 LOD lag mean 20.4% (max 39%) -> 2.6% with holes 0.00%; teleport 11.0 -> 8.3 s.
- Ahead order, view 12, same binary A/B (TERRANE_AHEAD off -> on): fly34 coarse ground in front 7.6% -> 2.2%, drops
  2,682 -> 1,204; after fly90 stops 11.7% -> 4.0%; during fly90 32.9% -> 30.4% (box is generation-bound there). Holes
  outside the view cone 0.01% -> 0.06% at fly34 (front holes 0.00% both).
- Settled captures (plaza, forest_edge_wide, lake_bed_top) match main within run-to-run noise (plaza 0.06% of pixels vs
  0.03% between two main runs; the other two are below their own noise from fish and foam).
- `cargo test --release -p terrane_core` (359, boundaries included) and `-p terrane_app --lib` (383, shader validation).

## Not verified
- Nothing on a real GPU or on Nate's PC yet. The look of the crossfade, water and leaves while chunks stream is unseen.
- View 12 on this box still lags (LOD coarser than wanted) 20% during a 90 blocks/s flight and 24 s after stopping: the
  world thread is generation-bound here (61 s of generation over 2 threads in a 72 s run, 1.13 chunks generated per
  chunk meshed). The PC has about 10x the threads; measure there before touching generation.

## Next
- PC run: `TERRANE_NO_GEN_CACHE=1 TERRANE_STREAM_VIEW=12,5 TERRANE_STREAM_CHECK=all` on this build, then again with
  `TERRANE_COVER=off TERRANE_REVEAL_HOLD=on` (main's behaviour), plus a GPU look at the band while flying.
- "ground unloaded" at y 551 in the fly-up script is the collision lookup (only finest chunks hold collision and the
  finest ring does not reach the ground from there), not a render hole.

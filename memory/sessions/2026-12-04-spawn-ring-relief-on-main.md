# 2026-12-04: rolling ground past the spawn pad, on current main (thread "Make terrain near spawn less flat")

## Made
- `terrain.rs`: `spawn_ring_relief`, added in the spawn landmark's blend loop. Relief is zero on the pad and village
  and fades in past 56 blocks, out by the end of the blend. Only land above sea + 1 (ramps in over 5 blocks).
- `salt.rs`: `SPAWN_RING_HILLS` (0x5B6), `SPAWN_RING_MICRO` (0x5B7).
- `tests/core.rs`: grass colour bound 12 to 14, because the relief changes height and so the temperature that picks the
  biome weights. Main was 12; this change reaches 13.
- `terrane_app/src/capture.rs`: preset `spawn_ring`.

## Verified
- Probe, seed 7, ring 40 to 100 from spawn: flat share 93% (main) to 44%; height sd 0.72 to 2.64. Seed 2026: 48% to 32%.
  Pad (0 to 40) and the village stay exactly flat.
- `cargo test --release -p terrane_core -p orvale`: all pass, including the spawn sight-line and village tests.
- `cargo fmt --all -- --check`: clean.
- Bench, seed 7, 3056 chunks: 2.47 s (this change) vs 2.67 s (main), same machine. No load cost.
- Digest (`orvale --bin digest`): changes for seeds 7, 2026 and 1. Expected, since the digest covers chunks around spawn.
- Headless capture (xvfb, software Vulkan): `spawn_ring`, `plaza`, `spawn` render.

## Not verified
- Not seen on the PC GPU. The `spawn_ring` preset looks across woods, so it does not show the relief. A low view across
  open ground is needed to judge it.
- Not pushed. Waiting on Nate's go-ahead to open a new PR (the closed PR #52 notice asks for explicit approval).

## Next
1. Nate says go or no-go on the new PR.
2. Add a preset that looks across the open ground near the 60 to 100 block ring, so the relief is visible.

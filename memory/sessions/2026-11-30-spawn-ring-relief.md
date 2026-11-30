# 2026-11-30: rolling ground and more trees around spawn (thread "Make terrain near spawn less flat")

## Made
- `terrain.rs`: `spawn_ring_relief`. Past the spawn plaza's edge the ground rises into rolling hills (about 40 blocks
  across, up to a few blocks of rise), with block-scale micro-relief. Fades in from the plaza edge and out at the end
  of the blend. Only land above sea + 1 (ramps in over 5 blocks), so the shore is unchanged.
- `plan.rs`: spawn tree-free radius 56 to 48 (canopy reach is 6, so the sight line stays clear).
- `terrain.rs`: meadow tree scatter 0.12 + 0.40 x grove to 0.18 + 0.42 x grove.
- `capture.rs`: new preset `spawn_ring` (west of the plaza, looking east across the ring, seed 7).

## Cause (checked by probes on seed 7, before the change)
- The 40 to 100 block ring around spawn had a height standard deviation of 0.98 and was flat (slope under 0.1) on 88% of
  its land. Raw terrain there is only 1.65. The plaza blend was flattening it.
- Plains base hills are only about +/-5 blocks at this scale, so unblended plains are gentle anyway.
- Grass and flower foliage (`foliage.rs`) is not placed by the world generator on main yet, so grass reads as a flat
  carpet. That is the foliage thread's work and was not touched here.

## Verified
- Probe, seed 7, ring 40 to 100: flat share 88% to 33%; height sd 0.98 to 2.46; ring 100 to 150 flat 72% to 50%.
  Seed 42: ring 40 to 100 flat 25% (lake shore). Seed 2026 flat share down too.
- Plaza (0 to 40 blocks) is still exactly flat on all three seeds.
- Meadow mean tree density, ring 100 to 200, seed 7: 0.247 to 0.314.
- `cargo test --release -p terrane_core`: all pass (16, 1, 13, 7, 8 across the test binaries), including
  `spawn_view_is_clear_and_the_paving_shows_at_every_level`.
- `cargo fmt --all -- --check`: clean. `cargo build --release -p terrane_app`: builds on Linux.
- Bench, seed 7, generation of 2744 chunks: 1.448 s on main, 1.373 s after (same machine, noise level).
- Headless capture (xvfb, software Vulkan), seed 7, presets `spawn`, `spawn_ring`, `plaza`, before and after. The
  `spawn` view still clears the sight line to the cairn.

## Not verified
- Not seen on Nate's PC GPU. Software Vulkan only, so judge looks roughly.
- The `spawn_ring` pose does not show the rolling ring clearly. Looking at the ring from a low angle, across the flat
  meadow, is the view that should show it. Nate should look in the game.
- The exact plain in Nate's screenshot was not matched to a location on seed 7; the relief fix targets the ring around spawn.

## Next
1. Nate runs the game and looks at the area around spawn, out past about 50 blocks.
2. Foliage (grass tufts, flowers) needs its thread merged to be placed by the generator.
3. If the plains beyond 150 blocks still read flat, the base hill amplitude in `base_parts` is the next lever (it affects
   every biome, so it needs its own decision file).

# Make capture shots repeatable

## Made
- Capture mode uses a fixed wave clock (`App::wave_clock`, 12 s); the game still uses real time. `Gpu::clock` carries it to the water pass.
- Water and prop maps, the seabed cell map and the pool's chunk map are `BTreeMap`s, so draw and build order is the same every run.
- `ChunkPos` derives `PartialOrd` and `Ord` (terrane_core, `lib.rs`), needed for the ordered maps.

## Verified
- Runs of the final build on seed 7 (two runs per preset, compared with `cmp` and per-pixel diff):
  - Byte-identical: underwater, shadow_close, plaza, terraces, desert_far (with the earlier build), ring_water in most runs.
  - Still differ by a few pixels: spawn (1 px), far_view (13 px), leaves (26 px), ring_water (20 to 120 px of 921,600).
    Max channel difference on those is 25 to 80. Before this change the same presets differed by 1,000 to 270,000 px.
- The residual is a rare race, not understood. Not the chunk drain (Synced follows the Mesh messages).
- `cargo test --release -p terrane_core` and `-p terrane_app`: pass. `cargo fmt --all -- --check`: clean.

## Not verified
- Look on the PC GPU. The water now animates at a fixed 12 s in captures, so the PC screenshots will show that phase, not the live motion.
- Windows and macOS builds (CI).

## Next
- Find the residual race: candidates are the frame reading the world's messages and the shot timing, or the
  lavapipe rasteriser. A PC run with the same presets will say whether it is software-only.

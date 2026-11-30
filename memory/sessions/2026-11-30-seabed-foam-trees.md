# 2026-11-30: shore foam, denser trees, seabed patches and props (thread `claude/project-thread-xh97us`)

## Made
- Foam only on shore water. `mesh.rs` `water_quads` sets bit 48 on a water quad when land touches it
  from a side, at its level or the one below. `water.rs` passes it in the vertex green channel, and
  `water.wgsl` multiplies foam by it. Open water gets no foam.
- Calmer open water. Caustics, shimmer and glitter fade out by about 4 blocks of water depth
  (`near` mask in `fs_surface`). Prop tint toward deep water is 12%.
- Trees: forests 0.70 to 0.85 density, meadows 0.22 base with groves up to 0.72 (`grove()` in `terrain.rs`).
- Perlin-style gradient noise: `noise::perlin`. Seeded unit gradients, so patches are round and have no grid.
- Underwater ground is Perlin patches of Sand, Gravel and Clay (`seabed_material` in `terrain.rs`).
  Fine patches in the shallows, broader patches deeper, clay pools in deep water. Steep banks stay stone.
  `Clay` and `Gravel` are new blocks at the end of the enum, so saved palette indices do not move.
- Seabed props (`seabed.rs`): rocks gather in noise patches, with sandy gaps between them. Three forms:
  boulders (about a block across), flat slabs, and pebble clusters, in warm stone with moss caps on some.
  Seagrass gathers in noise meadows, in clumps of 4 to 6 blades, 1.4 to 2.4 blocks tall, green to olive,
  two voxels wide on some blades.

## Verified
- `cargo test --release --workspace`: pass, including `only_water_beside_land_is_flagged_as_shore`
  and `rocks_are_bigger_than_before`.
- Core test time: about the same as before (the noise calls are cheap).

## Not verified
- Nothing seen on screen. The PC capture is the check for foam, meadows, groves, rocks and patches.
- Underwater tint and fog are not changed here; the rendering roadmap covers the underwater view.

## Next
1. Nate or the coordinator runs the PC capture on a lake and the sea floor.
2. Route seabed props through the fine-voxel layer (`terrane_props`) once the main.rs split lands.

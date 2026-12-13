# Light stutters (12 Dec 2026)

## Made
- `light_grid.rs`: the lantern occupancy grid (32 blocks cubed) is packed with 8 chunk lookups and whole-row `u32` copies instead of 32768 per-block hash lookups. `Collision::occ_bits` exposes a chunk's bits.
- `LightGrid::chunk_changed`: a chunk arriving or leaving only marks the grid dirty if it overlaps the cube. Before, every chunk message repacked it, so streaming repacked it nearly every frame.
- `Gpu::shadow_caster_changed`: a level 0/1 mesh arriving or dropping redraws the sun depth map only if the chunk is inside the box the map was last drawn for (`shadow_light`). `TERRANE_SHADOW_ALWAYS=1` restores the old redraw-on-every-chunk rule for A/B.

## Verified (and how)
- Test `light_grid::tests::fast_pack_matches_per_block_lookups`: new bits equal the old per-block pack for 4 eyes, aligned and not, with holes. Release timing, 4-core cloud box: old 1003 us, new 3 us per pack.
- Headless lavapipe capture (presets spawn, shadow_close, seed 7, 960x540): default vs TERRANE_SHADOW_ALWAYS=1, PIL difference bbox None, max 0.

## Not verified
- Real frame-time effect on a GPU: lavapipe cannot show shadow pass cost. Needs `TERRANE_FRAME_LOG` + `TERRANE_FRAME_LOG_SETTLED` on the PC while streaming, default vs `TERRANE_SHADOW_ALWAYS=1`, compare `span_shadow_max` and `p99`.
- The "light stutter" Nate meant is a guess (lanterns/shadows during streaming and edits). Baked block light (`TERRANE_BLOCK_LIGHT=1`, off by default) remeshes only touched chunks and was not changed; its edits do not remesh neighbours across borders (`edit::touched`), a separate correctness gap.

## Next
- PC run of the A/B above. Per-frame `LampFade::pack` sorts all loaded lanterns each frame; fine at village size, revisit if a span shows it.

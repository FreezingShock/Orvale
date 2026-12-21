# 2026-12-21 Horizon line, creature light, distance flaws (render audit items 1 to 4)

## Made
- `atmosphere.wgsl`: `sky_curve` / `sky_shown`, one tone curve for the sky above, below the horizon and in the fog.
- Creature and held item light: `mesh.lamps` carries each source's level, `LampFade` packs `2 * level + fade` in w and
  ranks sources by distance less level, `lamp_light` and `prop_lamps` read the level. Before, every source was a lantern.
- `water.wgsl`: each wave fades as it shrinks to a few pixels (no rings on the sea).
- `lod::FINE_FADE` = 0.5 (and `shader.wgsl`): rows of sky dots near a ring seam. Cause: a coarse surface one block
  higher is met nearer the camera, so the coarse copy had yielded there while the fine copy faded at its own hit.
- Folded in PR 1157 (warmer lavender rain sky), checked with the new curve.

## Verified (and how)
- lavapipe before and after: `far_view`, `tall_meadow_vista+h=18.5`, candle room (`TERRANE_CANDLE_LAB`), rain.
- `seamscan` on the dotted pose (seed 7, eye 376 62 656): 355 see-through pixels before, 0 after.
- `cargo test` for terrane_core and terrane_app, boundary guard.

## Not verified
- Real GPU look and frame time (PC check queued through the coordinator). The narrower fade band (32 blocks at the
  first seam, was 64) may make the hand-over easier to see in motion.

## Next
- Read the PC captures; if the hand-over shows, try a wider coarse yield in place of the narrower fine fade.

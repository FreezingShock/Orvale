# Item models: icons, drops, held items, placed plants

## Made
- `crates/orvale/src/item_look.rs`: one box model per item (blocks, plant sprites, a fuller grass tuft for the grass
  item, log, sap, gem dust, sapling, tools by action, armour, charm), `plant_sprite` for placed plants.
- `crates/terrane_app/src/icon_bake.rs`: generic CPU baker (ortho view, depth buffer, 4x4 samples, outline).
- `crates/terrane_app/src/hud/model.rs`: icon textures (cached), `draw_drop` (rarity rim, own-colour halo and pool),
  `draw_held` with first- and third-person grips. Slots and the drag ghost paint the icon.
- `crates/terrane_app/src/actor.rs`: `Frame::boxes`, `Frame::hull`, `Frame::pool`, `Layer`.
- First-person hand holds the selected stack (`hand::arm_matrix`, `hand::view_to_arm`); the third-person figure too.
- Placed plants: `terrane_core::block::{mark_prop_block, is_prop_block}`, `mesh::class_of` treats them as air,
  `player::is_solid` lets the body through, `PlantContent::placed` (default None), the app mesher adds a prop per
  placed plant, `orvale::ground::mark_prop_blocks` runs when the world thread starts. `oak_log` places a trunk.
- Captures: `hand_hold_grass`, `hand_hold_block`, `hand_hold_axe`, `edit_place_grass` then `place_grass_view`,
  `dwarf_hold`, `hud_drops_close`. The `hud_*` demo bag now also has grass, cobble and a grass block, and
  `hud_drops` has a grass tuft and a grass block drop.

## Verified
- `cargo test --release -p orvale` (196), `-p terrane_app` (116), `-p terrane_core` all pass; `--test boundaries` passes
  (no new known break). `cargo fmt --all -- --check` clean; no clippy warnings in the new code.
- Icon sheet of every item (`TERRANE_ICON_SHEET=<file> cargo test --release -p terrane_app --lib icon_sheet`) checked by
  eye: grass reads as a grass tuft, blocks as blocks, tools as tools.
- Headless captures on Linux (xvfb, lavapipe), seed 7, four rounds: hotbar and Pack icons, drops with rims, the grass,
  block and axe in the first-person hand, a placed grass tuft standing as a sprite on a placed grass block, dwarves
  holding items. Copies in the project files under `item-models/`.

## Not verified
- Not seen on the PC's GPU or in a live window. The rim relies on depth writes from clear (alpha 0) triangles in the
  actor pass; the software renderer shows it right, the PC must confirm.
- Generation is unchanged (marks are set only by the game, and no generated chunk holds a plant block), so no digest run.
- The held block in first person is small and dim on lavapipe; its grip may need a nudge once seen on the PC.
- Third-person held items were seen only on the `dwarf_hold` showcase figures, not on the player's own figure.
- macOS build left to CI.

## Next
- Sapling as a placeable plant (needs a sapling block and sprite in the registry thread's files).
- Tool and item poses during the swing (the held item follows the arm, but has no swing of its own).

## Follow-up: drop outline (same day)
- Nathan flagged the grass drop's rim: white lines ran through the blades. A plant's rim is now grown from a coarse,
  layer-filled shell with only its outer faces drawn (`Frame::hull_faces`), behind a clear depth-only copy. Checked on
  lavapipe (`hud_drops`, seed 7); not yet on the PC.

# 2026-12-15 Ore and ingot blocks, barrel, ladder, furnace facing

## Made
- 14 storage blocks, one per ore or ingot material: `iron_bars_block`, `iron_block`, `gold_bars_block`, `gold_block`, `coal_block`, `lapis_block`, `redspark_block`, `diamond_block`, `emerald_block`, `sunbrass_block`, `azure_steel_block`, `glow_steel_block`, `rime_diamond_block`, `verdant_block` (`blocks::STORAGE`, appended last of the table). Recipes both ways: 9 of the item makes 1 block, 1 block gives 9 (`gameplay/data.rs`). Art: metals are framed bar ends with banded sides, gems are crystal, coal is dark ore (`block_art.rs`).
- Furnace faces: `furnace` (front south), `furnace_w`, `furnace_n`, `furnace_e` and the lit four (`furnace_face.rs`). Placement turns the front to the player, as the chest's clasp turns. Only the front shows the mouth; the other sides are plain cobble-stone. The front is a new art field `Art::front` (face index plus one, packed in bits 26-28 of word 3); the shader (`surface`) and the CPU twin (`art_paint::paint`) read it.
- Barrel: 8 model states (`barrel.rs`): a closed barrel with its hatch on the front, and an open one with the hatch gone. Opens the chest's menu through `containers::Kind::Barrel` (own name, chest slots, its lid is the open state, no lid rig). Recipe: 6 planks and 2 sticks.
- Ladder: 4 wall states as one model group, placed like the lantern (`ladder.rs`, `models::ladder_groups`). The engine gets a climb set (`block::mark_climb_block`); `player.rs` holds the body still on a ladder, jump climbs at `CLIMB_SPEED` (3.2 blocks/s), crouch descends. Recipe: 6 sticks make 3 ladders.
- Container lab (`TERRANE_CONTAINER_LAB=1`) gained the storage row, barrels, a ladder and turned furnaces, with four new views.
- Script `docs/workflow/input-scripts/barrel_open.input`.

## Verified
- `cargo test -p orvale_core` passes (1119), including the id table, catalogue, variants, creative and sprite-count tests after updating their offsets.
- `cargo test -p terrane_core` passes (375), including the new `a_ladder_holds_the_body_and_climbs_on_jump` player test.
- `cargo test -p terrane_app --lib` passes (395), including the shader validation test (the WGSL edit parses and validates under naga).
- `cargo build --release -p orvale_game --locked` passes on Linux.
- Headless Xvfb captures (lavapipe, software renderer): `container_lab_storage`, `_furnace_faces`, `_barrels`, `_ladder` in /mnt/project-files/ore-blocks/. The ladder sits on the back wall; the barrel hatch faces the camera; the 14 storage blocks read as distinct colours.
- `barrel_open.input` headless: all 7 checks PASS (barrel places and is aimed, opens, shift-click moves cobble in, takes it back, closes).

## Not verified
- Not seen on a real GPU or on the Mac. Headless shots only.
- Ladder climb is unit-tested only. No script walks up a ladder yet.
- Storage art: the metal bar pattern reads as banded blocks, not clearly as ingots. Nate's eye needed.
- Barrel is a square cask in voxels, not round. Nate may want it rounder.
- The two open-state barrels and the lit furnace at the front were checked by one shot each.
- Furnace front toward a player standing diagonally is chosen by the larger look axis (same rule as the chest).

## Next
- Nate's call on the look of the storage blocks and the round barrel.
- A ladder script: place against a wall, climb, check the height.
- Loot path for barrel and ladder breaks follows the model base (`model::base`); confirm by breaking one in a script.

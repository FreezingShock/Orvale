# 2026-12-13 Trapdoors

## Made
- Trapdoors for all 9 woods: one item each, 16 blocks behind it (open/shut x bottom/top half x hinge side). `blocks::TRAPDOORS` (after the nature blocks, last ids), `trapdoors.rs` (state, art, sprites, groups, placement rule), recipe 5 planks + 1 stick -> 2.
- Placement (`worker::place_block`): side face = hinged on that wall, half from where the aim met it; top/underside = flat, hinged on the far side. Right click swaps open/shut at once (`UseKind::Door` path; no swing animation yet).
- Names: `variants::family_key` reads `_trapdoor_1..15`; creative shows state 0 only.
- Lab: `TERRANE_DOOR_LAB=1`, preset `door_lab`, views `door_lab_trapdoors`, `door_lab_trapdoor_roof`. Captures in /mnt/project-files/trapdoors/.
- A new wood adds one row to `TRAPDOORS` and one to `trapdoors::STYLES` (colours come from `doors::LOOKS`).

## Verified (how)
- `cargo test -p orvale_core` (1003 pass), `-p terrane_core`; release build of orvale_game; headless lavapipe captures of the row, open and roof states.

## Not verified
- Real GPU look, Mac, Windows; sound; no swing animation; standing in an open trapdoor's cell; ladders/climbing (none exist).
- Eight woods in the lab only; cherry's blossom face was not captured.

## Next
- Signs, then stone walls (own PRs).

## Signs (same PR, blocks only)
- Signs for all 9 woods: one item, 8 blocks (standing or wall x side), walk-through, `blocks::SIGNS`, `signs.rs`, recipe 4 planks + 1 stick -> 2. Placement: side face = wall sign, top of a block = standing sign facing the player. Lab views `door_lab_signs`, `door_lab_wall_signs`.
- NO TEXT YET (Nate chose four lines of text, 13 Dec): needs a per-world store (`signs.dat`, like `containers/store.rs`), a right-click editor, and drawn text (voxel art is too coarse at the 16 grid, so live text). Next PR.
- A new wood adds one row to `blocks::SIGNS` too.

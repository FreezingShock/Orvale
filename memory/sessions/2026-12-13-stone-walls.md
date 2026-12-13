# Stone walls, polished stones, stone bricks (13 Dec 2026)

## Made
- `blocks::WALLS`: 15 walls, one id each (cobble, mossy cobble, stone, dark stone, granite, andesite, slate, diorite, calcite, sandstone, brick, stone brick, polished andesite, granite, diorite). Ids are last of all, after `NATURE_DEFS` and the new `POLISH_DEFS`.
- `POLISH_DEFS`: polished andesite, granite, diorite and stone brick (code-generated art in `block_art.rs`; Veined and Brick patterns).
- `carpentry.rs`: every fence table is now indexed by "joiner" (`JOINERS` = fences then walls); `joiner(i)` gives (made of, name). Walls reuse the fence join rule (straight arms to walls, fences and whole cubes; corner arms on a diagonal when nothing joins the two) and the fence collider (0.6 wide, 1.5 tall). Wall art is thicker: a 6-voxel post, 4-voxel arms 14 voxels tall, stone courses; sprite names are `wall_<stone>_<piece>` (the model_ prefix broke the 32-char name limit).
- Recipes (`recipe_sets.rs`): 5 blocks -> 6 walls; 4 of a rock -> 4 polished; 4 stone -> 4 stone bricks.
- Carpentry lab: walls added (cobble corner, polished diorite against stone brick, polished granite diagonal), views `carpentry_lab_walls`, `_walls_east`.

- Slabs (`POLISH_SLABS`, real engine slabs via `carpentry::all_slabs`) and stairs (4 new `STAIR_BASES`, 32 names appended to the stair block, so ids after the stairs moved) for the polished stones and stone brick. Key length limit raised 32 -> 40 (`registry::valid_name`) because `polished_andesite_stair_south_top` is 33.
- Merged main (#1191 trapdoors and signs); the new ids come after them.

## Verified
- `cargo test -p orvale_core -p terrane_core -p terrane_app` pass. Headless lavapipe captures (/mnt/project-files/stone-walls/) show the walls, thick arms and a diagonal staircase.

## Not verified
- Real GPU. No slabs or stairs for the new stones yet. The wall item icon is the post with two arms, as the fence's.

## Found
- `TERRAIN_SLABS` and `TERRAIN2_SLABS` (granite, andesite, slate, diorite, calcite slabs, coarse dirt...) are never marked as engine slabs (`slab_info` is None for granite_slab), so they probably place as full cubes. Not fixed here.

## Next
- The village thread can use walls. Decide on the terrain slabs.

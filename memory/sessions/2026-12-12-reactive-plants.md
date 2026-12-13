# Reactive grass and leaves (12 Dec 2026)

## Made
- `terrane_app/src/wind.rs`: wind (direction, strength, clock), up to four bodies that bend plants, and the leaf rattle after a hit on a tree. Packed into two new `Globals` fields (`wind`, `touch`), read in `atmosphere.wgsl` (`wind_gust`, `wind_lean`, `touch_push`, `leaf_motion`).
- Plants (`fine.wgsl`): gust bands sweep across fields, bodies (player, nearest creatures) part and flatten the plants round their feet. Steps of a voxel, like the old sway.
- Leaves (`shader.wgsl` vs_main): leaf cards lean and tremble with the wind; a hit on a tree (crack stage or break, `tree_hit` in `frame.rs`) rattles the cards within 7 blocks for about a second and sheds a few leaves through `terrane_core::particles` (pool in `Wind::leaves`).
- `Wind::set_strength` is the weather's input (eased). Toggles `TERRANE_WIND=off`, `TERRANE_TOUCH=off`.
- Capture suffixes `+wind= +wt= +push= +pushaim +rattle=` (docs/REFERENCE.md). Shots in /mnt/project-files/reactive-plants/.

## Verified (and how)
- `cargo check`, release build of orvale_game, `cargo test -p terrane_app --lib wind` (3 new tests).
- Headless lavapipe captures: wind changes plants and cards; `plants_autumn+pushaim` shows the grass parted and flattened; `leaves_close+rattle` moves cards. No tearing seen.

## Not verified
- GPU cost on a real GPU (no bench run; the work is a few ALU ops per plant and leaf-card vertex; toggle exists). Needs a PC run of the leaf and meadow presets with `TERRANE_WIND=off` vs on.
- Live walking and a real tree hit by hand (no TERRANE_INPUT walk script run yet).
- The weather thread's own `wind` uniform: mine uses the same name and layout (xz direction, strength, clock); reconcile on rebase.

## Next
- Walk-through input script and PC A/B. Shed leaves could use the season colour. Creatures brushing leaves.

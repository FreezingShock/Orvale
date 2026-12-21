# 2026-12-13 Stained glass and panes

## Made
- 16 stained glass cubes (`<colour>_glass`) and 16 stained panes (`<colour>_glass_pane`), one per wool colour in `WOOL_DEFS` order. Ids are last of all (after the cactus): `blocks::STAINED_GLASS`, `STAINED_PANES`.
- Engine: `block::mark_glass` / `is_glass`; the mesher gives a marked cube the glass class (same rules as `GLASS`). The glass pass now takes each quad's colour from its block (`glass::vertices`, `shaped_vertices` take `color_of`).
- Game: `panes.rs` knows every pane (table by id), marks stained cubes as glass, panes join panes of any colour and any glass cube. Pane item icon takes its colour.
- Recipe: 6 stained glass -> 16 panes of that colour. Hub category/source lines for `_glass` and `_glass_pane`.
- Pane lab (`TERRANE_PANE_LAB=1`, preset `pane_lab`) has a stained row (views `stained_row`, `stained_close`).

## Verified
- `cargo test` terrane_core (344) and orvale_core (1036) pass; new tests in panes.rs.
- Headless lavapipe captures of the lab: all 16 colours render, panes and cubes match per column. Screenshots in /mnt/project-files/stained-glass/.
- Engine bench (seed 5015, 3 runs each): 5.39 to 5.63 s base vs 5.37 to 5.54 s new, same within noise.

## Not verified
- Real GPU look (PC/Mac). Glass colours are pastel by design of the glass shader (alpha 0.3 to 0.7).
- Different-colour glass cubes side by side hide the faces between them (one glass class), like same-colour ones.

## Next
- Dye recipe (8 glass + 1 `orvale:<colour>_dye` -> 8 stained glass) once PR #1228 (dyes) merges; keys are `orvale:<colour>_dye`.
- Stained glass slabs/stairs are not planned. Glass doors/trapdoors not planned.

## Rework (same day, Nate: no white streaks, seamless, fix glitches behind glass, night)
- Glass shader: no rim lines or glints; lit by ambient sky plus sun or moon, so glass dims at night and under cloud (it was always bright); deeper tints are more opaque.
- Glass pass culls back faces (quads are wound counter-clockwise from outside, tested). A glass face against a solid block no longer shares a plane with that block's own face, which flickered.
- Quads of chunks within 96 blocks (up to 6000 quads) are sorted back to front, re-sorted when the eye moves 0.2 blocks (`TERRANE_GLASS_SORT=0` turns it off).
- Pane posts and arms drop the faces inside their joints, including between panes of different colours (mesh.rs `shaped_faces`).
- Tests: winding of all six faces, sort order, sorted indices, joints in a row, joints between colours. Captures: `pane_lab` and `pane_lab+h=22` (night), views stained_row, stained_close.
- Bench (seed 5015): 5.39 to 5.63 s base, 5.39 to 5.69 s now, noise. Not measured on a GPU: the sort runs only with glass near the eye.
- Not verified on a real GPU. Light baked from lanterns still reaches glass only through vertex tint; glass does not cast shadows.

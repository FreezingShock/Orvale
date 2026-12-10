# Session: Pack faces, creative morph, Workbench slots, grey-out fix (10 Dec 2026)

## Made
- Creative is the Pack's third face (decision `memory/decisions/2026/2026-12-10-pack-three-faces.md`). `hud::Face`,
  `Hud::set_face`, `open_face`, `press_face`; `pack::faces` takes three weights; `pack::weights`; `CREATIVE_EXTRA`.
- Header face buttons with tooltips and keys (`pack::header`, `face_button`, `label_tip`); `icons::creative`.
- Creative face rebuilt in `orvale_game/src/menu/creative.rs` (`show(ctx, BookFrame, hud, profile)`): tabs, search with
  count, grid rows that fit the well, scrollbar, trash, drag to any empty bag or hotbar slot. Strip, footer, own hotbar
  removed; `Game::creative_strip` removed; `Game::creative` takes a `BookFrame`.
- Stagger on the gear face (four groups) and the creative face.
- Grey-out fix: face layers moved to the top each frame (`pack::show`).
- Workbench real slots: `slots::{Cell, PACK_CELLS, BENCH, BENCH_CELLS, CELLS, AllCells, pack_cells, pack_cells_mut}`;
  slot rules and `recipe::{match_cells, batches, craft_cells, fill_cells}` take slices; `hud.grid` is 13 cells;
  `workbench::Bench::apply(act, hud, profile)`; output tooltip is the item's own; right-click output clears.
- `hand_click` places the creative hand on any Pack slot.
- Hub key (M) also leaves the creative face while its search is empty, as the Pack key did.
- Hearthbook main page keeps `MAIN_BOTTOM` (10 pt) under the bottom row's names; gaps close first when short.
- New script `docs/workflow/input-scripts/menu_faces.input`; older creative and Workbench scripts moved to the new layout.

## Verified (and how)
- `cargo test --release`: terrane_app 295 pass (new: three wells fill the room, faces settle under random presses,
  face buttons clear of the title), orvale_game 27, orvale_core 716, terrane_core all pass. `cargo fmt --all` clean.
- Headless (xvfb + lavapipe, 1280x720): `menu_faces.input` 15 of 15 checks pass. Shots: the book no longer greys after a
  bag click; logs dragged and clicked into the Workbench, crafted, cleared; face buttons morph Inventory <-> Hearthbook
  and Creative <-> Hearthbook <-> Inventory; a creative click lands a stack in the bag.
- Captures `hud_creative`, `hud_book`, `hud_pack` at 1920x1080: creative shows six rows, labels clear of the edge.

## Not verified
- Real GPU look and feel of the morph and stagger at 60+ fps (lavapipe runs at about 2 to 5 fps, so only stills).
- Mac build (CI checks it).

## Next
- PC check: open each face from its key and from the buttons, spam the buttons mid-switch, click bag slots in the book.
- If Nate wants the creative search kept when leaving and coming back, drop the clear in `Hud::set_face`.

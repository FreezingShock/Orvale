# Inventory and crafting click audit (8 Dec 2026)

## Made
- **Root cause of dead bag rows (#635):** the Pack's `egui::Area` (`hud_pack`) was `.interactable(false)`. That stopped the
  Area taking clicks, but in egui 0.37 it also made the bag rows (slots 9 to 35) ignore clicks. The hotbar still worked
  because it is drawn outside the Area's input. Fix: `.sense(Sense::hover())` on the Area instead. The background no
  longer takes a click, so it does not bring the Pack over the Hearthbook; the slots keep their own clicks.
  `hearthbook_gap_click` still passes (book open, Options opens).
- **Crafting grid refused items:** a cell click with an empty hand read only the bag slot last clicked (`hud.selected`).
  That slot was often empty, so the grid refused. Now it falls back to the selected hotbar cell's bag slot.
- **Script checks:** `expect slot bag <0-35> <item|none>`, `expect slot hot <0-8> <item|none>`, `expect grid <0-3> <item|none>`,
  `expect hand held|empty` (a stack held by click, dragged, or taken from the creative grid). `Profile::bag_key` in
  orvale_core reads a slot's key, so terrane_app names no game crate in the new code.
- **Scripts:** `docs/workflow/input-scripts/inventory_rows.input` (survival: every row, left and right clicks, shift-click, crafting
  from hand and from hotbar) and `inventory_gamemodes.input` (Survival, Creative, Survival again).

## Verified
- Linux, headless under `xvfb-run`, 1280x720, seed 7. Before the fix, `inventory_rows` failed on every bag-row move. After it:
  inventory_rows 48 PASS, inventory_gamemodes 26 PASS, hearthbook_gap_click 2 PASS.
- Regression batch, all PASS: pack_move_item_count, pack_click_stack, pack_drag_move_stack, pack_move_block_stack,
  pack_drag_close_while_held, pack_armour_equip, creative_menu, creative_drop_delete, creative_trash, creative_grab_place,
  creative_first_open, workbench_grid_craft, chat_close_then_m, hearthbook_main_clicks.
- `cargo fmt --check`; `cargo test --release` for terrane_core (246 pass, boundary guard green), orvale_core (578 pass),
  terrane_app (249 pass).
- `cargo build --release -p orvale_game -p orvale_launcher --locked`.

## Not verified
- Windows, macOS and the Nate PC GPU: not run. The GPU check should run `inventory_rows` and `inventory_gamemodes` after merge.
- Mouse-only clicks in a real window (the scripts inject clicks through the app's handlers).
- The intermittent right-click failure Nate described: the rows script covers right-click on every row and passes, but I did
  not reproduce a flaky case. It may be the dead bag rows (now fixed) or a timing issue I could not trigger headless.

## Audit findings, not changed
- In Creative, E does not close the creative window while it is open: the window's search box takes the keys. Escape closes it.
  This looks like a design choice, so I left it. Confirm with Nate.
- Clicking an occupied hotbar cell in the Pack picks its stack up; it does not select the cell. Keys 1 to 9 and the wheel select.
- The crafting grid takes a material only from the hand, or from the selected cell when the hand is empty. A click on a cell that
  already holds a kind adds nothing when the hand is empty (only the hand or a right click changes it).

## Next
- GPU check on the PC after merge (`inventory_rows`, `inventory_gamemodes`, `hearthbook_gap_click`).
- Decide whether E should close the creative window.

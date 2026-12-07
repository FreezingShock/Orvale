# Session: creative menu drag and scripted check (2026-12-07)

## Made
- Drag from the creative grid onto an empty hotbar slot. The held stack shows as a ghost under the pointer. A release
  over a full slot, or outside the hotbar, drops nothing. State: `Hud::creative_held`.
- `docs/workflow/input-scripts/creative_menu.input`: enters Creative mode with `/gamemode creative`, presses E, clicks
  an item, drags one onto hotbar slot 8, then clicks the Pack tab and closes with Esc. Checks the bag counts and the
  panel state. Listed in `docs/workflow/scripted-input.md`.

## Verified (and how)
- `TERRANE_INPUT=docs/workflow/input-scripts/creative_menu.input` under Xvfb, `cheats = true` in a settings folder:
  report shows 7 of 7 checks PASS, exit 0. Shots: `/mnt/project-files/creative-menu/creative_drag_hotbar.png` (two
  64-stacks of autumn leaf in the hotbar) and `pack_tab_gear.png` (the Pack's gear face after the tab).
- `cargo test --release -p orvale_core`: 405 pass. `-p terrane_app`, `-p orvale_game` and the boundary guard: pass.
  `cargo fmt --check`: clean.

## Not verified
- Software renderer only. No PC GPU run yet.
- The script checks the counts, not which hotbar slot the drop used (the slot shows in the capture).
- Bag key: blocks are stored under the bare name (`autumn_leaf`), not `orvale:autumn_leaf`. The script uses the bag key.

## Next
- Armour and Special stay empty until content exists. PC capture after merge.

# Session: Workbench grid polish after Nate's feedback (7 Dec 2026)

Follow-up to PR #459 (merged). Nate's note: remove the Reforge section (reforging moves to an anvil later), centre
the crafting block, make the recommendations icons the size of the bag slots with the craftable count bottom-right,
move names and details to the tooltip, and fix the spacing.

## Made
- Reforge tab and its page removed from the Workbench. The Workbench page now has the one-line header, the grid,
  the arrow and the output centred, a divider, and three recommendation slots (bag size, 50 px) under a label.
- Each recommended slot shows the craftable count (how many times the bag holds the recipe) in its bottom-right
  corner. The name and details moved to the shared tooltip, with a "Craftable" line.
- `orvale_core` `Suggestion` gains `craftable`, the whole crafts the bag holds (min over ingredients of count/need).
- Input script `workbench_grid_craft.input` updated for the new layout (8 checks).

## Decisions
- Recommendations stay on the right of the crafting block, side by side with it, not stacked below the grid: the
  well is too short for a second row at 1280x720.
- Empty recommendation places keep their outline, so the three slots always read as a row.
- `hub::page(Tile::Crafting)` still builds the old reforge data, but the Workbench no longer uses it (only its chips).
  Left in place; removing it belongs with the anvil work.

## Verified
- `cargo test --release` for terrane_core (180), orvale_core (423, including the craftable assert), orvale_game (11),
  terrane_app (204): pass on Linux. Fmt check run before the commit.
- `cargo build --release -p orvale_game -p orvale_launcher --locked` passes on Linux.
- Headless xvfb run of the input script: all 8 checks pass. Shots before/after under /mnt/project-files/workbench-grid/.

## Not verified
- GPU look on the PC; Windows and macOS builds; window sizes other than 1280x720.

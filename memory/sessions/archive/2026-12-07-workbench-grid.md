# Session: Workbench as a 3x3 crafting grid (7 Dec 2026)

Thread: "Turn the Workbench into a crafting grid" (project Orvale, Nate's request in the project chat).

## Made
- `orvale_core::gameplay::workbench`: the grid model. A 3x3 plan of kind-and-count cells (each count held to one
  stack, 99). The output comes from `recipe::from_grid`, so it shows only when the bag holds the real counts.
  Craft once or as many as the bag allows (capped at 99 crafts per shift-click). Recommendations: craftable now
  first, then the fewest items missing; a recipe needs at least one ingredient in the bag to be offered; top 3.
- `orvale_core::hub::workbench`: tooltip view-model (cell, output, recommendation) reusing the Hearthbook's own
  `recipe_slot`, so the shared tooltip plate and recipe lines match the Recipe Book.
- `orvale_game` Hearthbook Workbench page (`menu/book/workbench.rs`, a child of `book.rs`): one-line header with the
  same icon, title and GEM DUST chip; grid and output with an arrow on the left; three recommendation rows on the
  right; Back and Close kept; a Craft/Reforge tab beside Close. Reforge shows the old page unchanged (Smithy, Kiln,
  tools, talismans, prefix rolls).
- Scripted Shift: `TERRANE_INPUT` `key down ShiftLeft` now sets egui's shift modifier (`terrane_ui::Ui::set_shift`).
  Before this a scripted shift-click crafted once, because the script's keys never reached egui's modifiers.
- Script: `docs/workflow/input-scripts/workbench_grid_craft.input` (9 checks).

## Decisions (made without asking)
- The grid is a plan, not a stash: laying out a recipe does not take items out of the bag. Craft takes them.
- Recommendations lay out the recipe's own ingredient counts, not whatever the bag happens to hold.
- Header is the one-line kind on this page. The stacked header left about 120 px at 1280x720 and the grid overlapped the foot.
- Clear is right-click on the grid, not a button, to keep the page inside the well.
- Reforge is a tab beside Close, not removed, so the Workbench's existing list is still reachable.

## Verified (and how)
- `cargo test --release -p orvale_core workbench`: 7 new tests pass (real counts, 8 logs to 32 planks, stack clamp,
  suggestion order, empty bag).
- `cargo build --release -p orvale_game -p orvale_launcher --locked` passes on Linux (Linux needed libasound2-dev).
- Headless run under xvfb with the input script: all 9 checks PASS (report in
  /mnt/project-files/workbench-grid/report.txt). Shots: wb_empty, wb_plank_laid_out, wb_one_craft, wb_shift_craft,
  wb_cleared, wb_reforge_tab. Looked at them: the layout fits the 1280x720 well, the output count preview and the
  tooltips read correctly, Reforge renders its old list.

## Not verified
- GPU look on the PC or the Mac. Headless shots use a software renderer; the look needs Nate's PC run after merge.
- Windows and macOS builds. CI runs them; this box is Linux only.
- Dragging a stack from the bag into a cell: not built. Cells are filled only from recommendations.
- Other window sizes. The layout is tuned for 1280x720 only.

## Next
- Nate's look check on the PC (GPU check after merge). Open question: whether recommendations should prefer
  the recipe that uses the most of the bag, not the cheapest one (currently the Oak Axe is outranked by cheap tools).
- Drag-to-fill from the bag, if Nate wants it.

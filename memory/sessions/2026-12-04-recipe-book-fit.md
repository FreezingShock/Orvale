# Session: Recipe Book fit (4 Dec 2026)

## Made
- Recipe Book (Hearthbook) fits 1280x720: a page taller than the sheet shrinks its cells and row gaps (k >= 0.7).
- Slot words shrink with a squeezed slot.
- Duplicate locked "Iron Pickaxe" tile removed (the known recipe already lists it).
- Resume tile line: "Back to game".

## Verified
- `cargo test --release -p orvale`, `-p orvale_game`, `-p terrane_core --test boundaries`: pass. `cargo fmt --check`: clean.
- Headless capture (lavapipe, xvfb, seed 7, 1280x720) of hub_recipes and hub: the 21-slot page fits, names fit their tiles.

## Not verified
- Not on a GPU or the Windows PC. Not checked at other window sizes.
- Playtest findings still open (see the playtest report in /mnt/project-files/playtest-2026-12-04/REPORT.md):
  the Oak Axe grid preview (by design per `the_grid_makes_the_axe_from_its_kinds_in_any_order`, ignores counts),
  the Storage vs Pack counts (PR #254 owns that), the Pack name tag (hud/mod.rs, PR #254 area),
  the grass tuft drop (its model is 1.00 x 1.00 x 1.00, the same box as a stone cube, so no size change was made),
  the centre-screen seam and the drop outlines (PC GPU).

## Next
- Oak Axe grid preview: decide whether the grid should show the recipe's counts (design question for Nathan).
- After #254 merges: check the Storage and Pack counts, and the Pack name tag.

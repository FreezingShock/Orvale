# 2026-12-13 Sugarcane, paper, leather, book cost

## Made
- Sugarcane block (`orvale_core/src/sugarcane.rs`): a walk-through model of four jointed stalks, bladed top and plain stem.
  Placed on a cane, or on sand, dirt or grass with water beside the ground block. Breaks by hand fast, drops itself, and
  takes every cane stacked above it (as the cactus does).
- Shore worldgen (`terrane_core/src/reeds.rs`, generic, level 0): stands of 1 to 3 on sand or dirt with water at the foot,
  gathered into clumps by a slow field. Pure function of seed and columns. Wired in `gen.rs` beside the cacti.
- Paper: 3 sugarcane make 3 paper (crafting grid). Leather: a hide cooked in the furnace (120 ticks).
- Book cost: the old placeholder 2 Wool is now 3 Paper + 1 Leather (`gameplay/book.rs` `PAGES`).

## Verified (and how)
- `cargo test --release` on terrane_core, orvale_core, terrane_app, orvale_game: all pass (Linux, headless).
- `woodfind` on seeds 7 and 2026: sugarcane appears (best chunk 13-14 blocks), so the rule reaches real coasts.

## Not verified
- Not seen on a GPU: the cane art, its icon, and how dense the stands look on a real beach.
- The book-binding screen at the enchanting table is not built here: that file (menu/station.rs) belongs to the
  "Make the enchanting table work" thread. Binding rules already charge the new cost.

## Next
- GPU capture of a beach with cane; tune density (`reeds.rs` SPARSE, STAND) if it is too thin or thick.
- Table screen should show the cost line "3 Paper, 1 Leather" (read `book::PAGES`).
- Cane could break when its water is removed; not done.

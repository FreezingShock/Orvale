# Session 2026-12-08: Hearthbook front page spacing

## Made
- Main page (`crates/orvale_game/src/menu/book.rs`): every icon row now has a one-line name under its icon
  (`main_name`, `LABEL_H`). The three icon rows share one row gap (`main_layout`), and the blank row before
  Options, Resume and Waystones is cut from 18 to 10 pt. Labels use the tile names, with no tag line (no room).
- Page order and the reused slot code are unchanged.

## Verified (and how)
- `cargo test --release -p orvale_game book`: 6 passed (includes the every-slot and no-overlap checks).
- Headless capture `preset:hud_book` at 1920x1080 under Xvfb + lavapipe, before and after. Pictures in
  `/mnt/project-files/hearthbook-front/`. The capture harness panics with an index error after writing its
  picture; the PNG is complete.

## Not verified
- Not seen on Nate's PC (GPU). Spacing is checked on a software renderer only.
- Tooltips on the labelled slots were not captured.

## Next
- Nate's look on the PC after merge. Decide whether the labels want the Skills-style tag line (needs taller rows).

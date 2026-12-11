# Session: Hearthbook not closing on Escape (8 Dec 2026)

Base: origin/main. Found while fixing move_after_menus (PR #623).

## Made
- `hud/mod.rs` `shut_pack` also clears the book flag (`set_book_open(false)`). Before, Escape hid the Pack and the book
  but left `book_open` true, so the next M reopened the Pack already showing the book and needed a third press.
- `move_after_menus.input`: the Hearthbook step now asserts `expect book open`, Escape, `expect book closed`.

## Verified (and how)
- Headless Linux, Xvfb, seed 7, before the fix: M, Escape -> `book closed` FAIL (got open). Screenshot after Escape shows
  no book or Pack, so the bug is the stale flag, not a visible panel.
- After the fix: M, Escape, M, M: all book checks pass. move_after_menus: 15 PASS, 0 FAIL.
- `cargo test --release -p terrane_app`: 247 pass.

## Not verified
- On the PC. Mac not run.

## Next
- Check the next PC GPU check's hearthbook scripts.

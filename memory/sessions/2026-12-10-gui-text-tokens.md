# GUI audit, slice 1: text sizes on the theme scale

## Made
- Creative menu, hotbar key numbers and the launcher's version and key labels now use the `theme` size tokens instead of raw sizes.
- Hotbar key digits, creative footer hint and item count: 13 px to 14 px (`theme::MIN_TEXT`), the floor `theme.rs` already documents.
- Creative tab title 20 px to `SIZE_BUTTON`; search and tag labels 15 px to `SIZE_CAPTION`; launcher version 15 px to `SIZE_CAPTION`; launcher key labels 14 px to `SIZE_LABEL`. Same numbers, so no visual change.
- `hotbar.rs` uses the literal 14.0 and not `theme::MIN_TEXT`: importing `orvale_core` into an engine file names the game and fails the boundary guard.

## Verified
- `cargo build --release -p orvale_game -p orvale_launcher --locked`: passes on Linux (lavapipe box).
- `cargo test --release -p terrane_core` (includes the boundary guard): all test binaries pass.
- Headless captures `hud_creative`, `hud_creative_search`, `hud_drops` built before and after: in /mnt/project-files/gui-audit/.
- Same build captured twice differs over the same region (animation phase), so the before/after pixel diff does not isolate the text change. Read the after shots by eye only.

## Not verified
- Nothing seen on the GPU or on Windows/macOS. No PC run (no device linked).
- Launcher and hotbar rendering at the new 14 px size on real screens.

## Not done (open audit items)
- Off-scale sizes left on purpose: launcher 16 px labels (ui.rs 250, 372, 933; main.rs 1478) sit between CAPTION (15) and BODY (18). Needs Nate's pick.
- `hud/mod.rs` 15 px and creative/launcher duplicated chamfer maths (`launcher ui.rs bevel_points` vs `terrane_core::chamfer`).
- Hearthbook tooltip and `bag_tooltip` duplicates listed in docs/kb/PATTERNS.md.

## Next
- Pick launcher 16 px: keep, or move to SIZE_BODY (18) and check fit.
- Fold the duplicate tooltip painters into `menu/tooltip.rs`.

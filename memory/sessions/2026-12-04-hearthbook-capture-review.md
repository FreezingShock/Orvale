# Hearthbook capture review (layout pass on the real GPU)

Started from the Hearthbook branch (`claude/project-thread-0y2c6h`, tip 55d5594). Pushed to
`claude/project-thread-pxu5yp` instead, because this session's git rules name that branch.

## What changed

- `crates/terrane_app/src/menu/hub.rs`
  - A soft fade (30 px, `FADE_H`) over the bottom of each page's scrolling cards, drawn by `fade_down`. A card cut by
    the scroll edge now dissolves into the sheet instead of stopping mid-line (Hearth Level milestones, Waystone
    landmarks, Profile stat families, Skills stats).
  - `area()` turns off `fade_in`, so a page captured on its first frames is not washed out (see PITFALLS).
- `crates/terrane_app/src/menu/liquid.rs`: `SHEET_TOP` made `pub`, so the fade matches the glass sheet's colour.
  Stone uses `theme::PANEL` for the fade.

## Verified

- `cargo build --release -p terrane_app` builds (one warning, pre-existing: `blade` unused in `crates/orvale/src/sprites.rs`).
- `cargo fmt --all` run.
- `cargo test --release -p orvale`: 109 passed.
- Ran the capture presets `spawn+hub`, `spawn+hub+hub_tip`, `spawn+hub_skills`, `spawn+hub_level`, `spawn+hub_profile`,
  `spawn+hub_collections`, `spawn+hub_warps`, `spawn+hub_talismans`, `spawn+hub+stone` on the PC GPU and read each PNG.
  Every page's title reads at full brightness after the fade-in fix. The stone hub is a clean plate.
- The tooltip (Skills, `spawn+hub+hub_tip`) clears its text on every side at 2x zoom.

## Not verified

- Glass vs stone fade colour is matched by eye from pixel samples, not by a side-by-side with the live game.
- Not run in the game window: captures only, as the brief asks.
- The Marcellus font draws zero like the letter O ("Lv O", "Tier O"). Left as is: a font question, not layout.

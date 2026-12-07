# Session: Hearthbook Skills pages (6 Dec 2026)

## Made
- Skills page with seven skills in a 5 + 2 layout, each slot with its own icon and tooltip.
- A skill page per skill: header slot top middle, 1 to 25 / 26 to 50 switcher, levels as a snake of five-slot rows,
  milestones with the skill's icon, lock on later levels.
- Breadcrumb on every Hearthbook page (`header` draws the trail; parents are clickable).
- Two new pixel icons (tome for Enchanting, hammer for Carpentry).
- `orvale_core::hub::skills` holds the data; `Page::HubTrack` now takes a `HubSkill` and a half.
- Capture presets: `hub_*` names route to the spawn view in `terrane_app/src/capture.rs`, so the skill pages can be captured.
- Docs: `docs/game/HEARTHBOOK.md`, `docs/kb/app/hearthbook.md`, decision `2026-12-06-hearthbook-skills-pages.md`.

## Verified (and how)
- `cargo test --release -p orvale_core -p orvale_game`: all pass, including the new skills tests and the existing hub
  tests that walk every page and track.
- `cargo test --release -p terrane_core --test boundaries`: passes.
- `cargo fmt --all -- --check`: clean. Clippy on the changed crates: no new warnings after an `allow` on `header`.
- Headless captures on this Linux box (Xvfb plus software Vulkan, 1280x800 and 1024x768): skill overview, Mining levels
  1 to 25 and 26 to 50, Enchanting, Carpentry 26 to 50. Checked the PNGs by eye; the header text and milestone labels fit
  after the fixes.

## Not verified
- Not run on Windows or macOS, and not on a real GPU. The captures are software rendering.
- The balance of the milestone text and the per-skill bonuses is placeholder content.
- The snake's connecting line is faint at this size; not judged on a real display.

## Next
- Nate decides Enchanting and Carpentry pad buttons, and General's place (see the decision file).
- A test that the breadcrumb of each page matches its trail.

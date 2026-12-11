# 2026-12-07 Skill accent colours (first pass)

## Made
- `crates/orvale_core/src/hub/accent.rs`: one muted accent per Skills-page skill (Combat ember, Mining slate-violet, Foraging moss, Farming wheat, Fishing teal, Enchanting dusk rose, Carpentry cedar), `NEUTRAL` for non-skills, `of_sprite()` lookup. Tests: every hue is distinct from the others and from neutral.
- `crates/orvale_game/src/menu/book.rs`: a skill slot gets a faint wash behind its icon and an inset edge in its hue (`Look.accent`). Its tooltip border uses the same hue. Non-skill slots are unchanged.
- Capture: `hud_book_skills` (existing preset) in `/mnt/project-files/skill-colours/`.

## Verified (and how)
- `cargo test --release -p orvale_core accent`: 2 passed.
- `cargo build --release -p orvale_game`: builds. One warning, pre-existing in `menu/versions.rs:171`.
- Headless capture (Xvfb, software renderer) of `hud_book_skills`: the seven edges show their hues. Looked at the PNG.

## Not verified
- Not seen on a GPU (PC or Mac). Headless only.
- Tooltip border hue not captured (needs a hover).
- Track page (`hud_book_track_mining`) captured but not reviewed; this PR does not change it.

## Not done (follow-ups)
- XP bars: the only `bar()` caller is the tile banner, and Tile::Skills has none. The per-skill XP bar still needs a home.
- Level-up toasts: `Kind::LevelUp` is generic ("Level 4 reached"), not per skill. Needs a skill-level event first.
- Collections and Recipe Book crumbs: Collections are not skills, so no accent. Recipe files wait for PR 432.
- Profile attribute slots: the profile thread owns those; hand it `hub::accent::of_sprite`.
- Enchanting and Carpentry hues exist, but they are not in `Skill` (the button enum), so they show on the Skills page only.

## Next
- Decide where the XP bar and the per-skill level-up toast go, then wire `accent::of` into them.

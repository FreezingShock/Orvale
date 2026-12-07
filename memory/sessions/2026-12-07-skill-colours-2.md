# 2026-12-07 Skill accent colours, pass two

## Made
- `hub/accent.rs`: `of_button()` (Profile skill slots), `of_cat()` (category hue: Mining slate-violet and so on; General neutral; Special gold `SPECIAL`).
- `book.rs`: the accent paint moved into `raised()`, so every raised slot with `Look.accent` gets the wash and edge. Skills page, Profile, and the page icon of a category or track page all use it.
- Skill pips (the level bar under each Skills-page slot) fill in the skill's hue. These pips are the only XP bar on those pages; the track page has no separate XP bar.
- Category pages (Collections and Recipe Book): the crumb and the page icon take the category hue.
- `profile.rs` (the profile page, owned by #434): skill slots take the button skill's hue; the page header stays neutral.

## Verified (and how)
- `cargo build --release -p orvale_game` and `cargo test --release -p orvale_core` pass.
- Headless Xvfb captures, six presets, in `/mnt/project-files/skill-colours/`: Skills, track, Collections Combat, Collections Special, Profile, Recipe Book Mining. Looked at the Profile and Mining PNGs.

## Not verified
- Not seen on a GPU. The toasts were not done: `Kind::LevelUp` is still generic.
- Special's gold (246,206,110) sits close to Farming wheat (222,180,92). Check on the PC.

## Next
- Toasts: wait for a per-skill level-up event, then tint the toast with `accent::of`.

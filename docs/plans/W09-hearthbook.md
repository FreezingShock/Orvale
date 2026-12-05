# W09: Hearthbook: skills pages and the main layout

Wave 3, after W02 and W06 merge. Goal: the Hearthbook's skill pages show the real button numbers, and the main screen
matches Nate's layout (4 Dec).

## Owns
- `crates/orvale/src/hub/*`
- `docs/game/HEARTHBOOK.md`

## Read first
`docs/game/HEARTHBOOK.md`, `docs/game/BUTTONS.md`, the mockup link in `CLAUDE.md`'s project memory (the Hearth Level top,
the row of Profile, Skills, Collections, Recipe Book, Quests, Storage; then Companions, Talismans | Workbench | Heirlooms,
Calendar; a blank row; Resume, Options, Waystones at the bottom).

## Steps
1. Check the main screen against the layout above with the Hearthbook presets (`+open`). Write the differences in the log.
2. Skills page: read the button ledger from W02's `buttons` module (read only). Show each skill's level, XP bar and presses.
   Do not change the button rules.
3. Fix the layout differences in `hub/` only. Keep the glass style for the Hearthbook.
4. Add one test per page that the page lists the right number of rows.

## Tests
- `cargo test --release -p orvale hub`
- `cargo test --release -p terrane_app` (headless menu tests)

## Capture
`+open` on the main screen, the skills page, and the profile page. Compare with the mockup pictures in the project files
(`central-menu/pages/skills.png`, `central-menu/pages/profile.png`). Post before and after.

## Done when
The main screen matches the layout, the skills page shows real numbers, and the screens are checked in pictures.

## Not in scope
Companions, Talismans and Heirlooms content (they are placeholders until Nate names the content).

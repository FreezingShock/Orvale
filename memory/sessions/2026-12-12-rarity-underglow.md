# Session 12 Dec 2026: rarity outline Underglow

## Made
- Seven-look mockup round (captures `hud_rarity_<surface>_<look>`), Nate picked Underglow. Built it: `RarityLook` is now Underglow only; `paint_rarity` is public and takes the cell's cut.
- Hearthbook Collections slots call `paint_rarity` when unlocked; `Look` got a `rarity` field, separate from the skill `accent`.

## Verified (and how)
- Release build of `orvale_game` compiles; headless lavapipe captures of hotbar, Pack and creative show Underglow on all seven rarities (`/mnt/project-files/rarity-outline/underglow/`).

## Not verified
- Real GPU look. The Hearthbook's unlocked state: the sample profile has nothing unlocked, so only the locked (no rarity) state was seen.
- CI (core-tests, app-windows, app-macos) not yet run.

## Next
- Check Underglow on the PC; watch it on a tall item like a pickaxe in the Hearthbook.

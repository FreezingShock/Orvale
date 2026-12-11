# Session: health and fall damage (8 Dec 2026)

## Made
- `crates/orvale_core/src/health.rs`: `Vitals` (hp, regen timer, hit flash, tint, death timer), `hurt` with Defense
  (`amount x 100 / (100 + Defense)`), `tick` (regen after 5 s, base 1 HP/s plus Regeneration), `respawn`, `Fall`
  (landing height; water and flight cancel), `fall_damage` (safe to 3 blocks, 5 HP per block past that).
- App wiring (`app/frame.rs` `update_health`): landing hurts in survival only; creative is immune; death shows a
  notice, freezes the body for 2 s, then respawns at the plaza with full health and nothing lost.
- HUD (`hud/health.rs`, `hud/mod.rs`): the health bar reads `Vitals` (was full at its total) and brightens on a hit.
  A floating damage label ("-12") rises from the bar and fades over 1 s. Hits close together add up. No red tint
  (Nate, 8 Dec 22:03: the red flash was removed).
- View shake on a hit, scaled by the loss (up to 0.06 rad, dies over 0.3 s). Applied to the drawn view only
  (`app/frame.rs` `shaken`). Options: "Screen shake on a hit" (setting `screen_shake`, default on).
- Hurt sound: `Event::Hurt` -> `Ui::Hurt` (a low thud, `orvale_core/src/sound/ui.rs`).
- Capture presets `hud_health_full`, `hud_health_low`, `hud_health_hit` (`app/character.rs` `health_shot`).
- Script language: `expect health <min> <max>`, and `log` prints `hp`.
- Input scripts `docs/workflow/input-scripts/health_ledge_fall_6.input`, `health_ledge_fall_20.input` and
  `health_water_drop.input` (6 and 20 blocks into the sea at x -120, z -12, found by the dev bin `waterfind`).
- Fix found by the scripts: the spawn settle and the title/menu were counted as a fall (hp 58 at spawn). The fall
  tracker is now kept empty while the spawn settles, a menu or the title is up, or a capture runs.

## Verified (and how)
- `cargo test --release -p orvale_core health`: 10 tests pass (defense, fall thresholds, hurt, death, regen timing,
  respawn, fall height on landing, water and flight cancel).
- `cargo test --release -p terrane_core`: no failures.
- `cargo build --release -p terrane_app` and `-p orvale_game`: build.
- `cargo test --release -p orvale_core`: 662 pass, 0 fail.
- Headless capture (Xvfb, lavapipe): `TERRANE_CAPTURE=preset:hud_health_full,hud_health_low,hud_health_hit`. Pictures
  in `/mnt/project-files/creatures-combat/health/`. Low shows 30/100, hit shows 60/100 and the "-12" label.
- Water (Xvfb, lavapipe): 6-block and 20-block drops into the sea at x -120, z -12 both end in the water (feet 46) at
  100 HP. Pass.
- Input scripts (Xvfb, lavapipe, 2 runs each for the 6-block one): 6-block drop: 100 -> 85.8 (loss 14.2). 20-block
  drop: 100 -> 15.8 (loss 84.2). Both pass their checks. Measured landing height is 5.84 and 19.8 blocks: the first
  physics frame of a drop is not counted, so the loss is about 0.8 HP less than the ideal 15 and 85.
- Panic check: on this branch the three health presets exited 101 with `index out of bounds` in `capture.rs:108`
  (run before the last rebuild). The same run on a fresh build of this branch exits 0, and origin/main (with its
  own presets) exited 0. Not reproduced after the rebuild; the cause is not known.

## Not verified
- Not run on GPU. Not seen on Mac or Windows. The shake and label are seen only in headless captures.
- The shake is a view turn, not a camera offset; it has not been judged by eye.

## Next
- Hostiles (Hollowed delver, Cairn archer): mockups before any model work, then bows, AI, persistence, one PR each.

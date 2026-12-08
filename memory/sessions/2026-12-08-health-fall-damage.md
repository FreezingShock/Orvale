# Session: health and fall damage (8 Dec 2026)

## Made
- `crates/orvale_core/src/health.rs`: `Vitals` (hp, regen timer, hit flash, tint, death timer), `hurt` with Defense
  (`amount x 100 / (100 + Defense)`), `tick` (regen after 5 s, base 1 HP/s plus Regeneration), `respawn`, `Fall`
  (landing height; water and flight cancel), `fall_damage` (safe to 3 blocks, 5 HP per block past that).
- App wiring (`app/frame.rs` `update_health`): landing hurts in survival only; creative is immune; death shows a
  notice, freezes the body for 2 s, then respawns at the plaza with full health and nothing lost.
- HUD (`hud/health.rs`, `hud/mod.rs`): the health bar reads `Vitals` (was full at its total), brightens on a hit,
  and a red full-screen tint shows on a hit and stays dark while knocked out.
- Capture presets `hud_health_full`, `hud_health_low`, `hud_health_hit` (`app/character.rs` `health_shot`).

## Verified (and how)
- `cargo test --release -p orvale_core health`: 10 tests pass (defense, fall thresholds, hurt, death, regen timing,
  respawn, fall height on landing, water and flight cancel).
- `cargo test --release -p terrane_core`: no failures.
- `cargo build --release -p terrane_app` and `-p orvale_game`: build.
- Headless capture (Xvfb, lavapipe): `TERRANE_CAPTURE=preset:hud_health_full,hud_health_low,hud_health_hit`. Pictures
  in `/mnt/project-files/creatures-combat/health/`. Low shows 30/100, hit shows 60/100 with the red tint.

## Not verified
- No scripted fall in the game: the fall path (landing from 4+ blocks) is tested only as pure logic, not in play.
- No TERRANE_INPUT script yet.
- The capture run panics at exit in `capture.rs:108` (`current()` past the last pose). It happens after the PNGs are
  written. Not checked against main.
- Not run on GPU. Not seen on Mac or Windows.

## Next
- A TERRANE_INPUT script: walk off a ledge of 4+ blocks, check the bar drops.
- Hostiles (Hollowed delver, Cairn archer) are approved in scope; mockups come before any model work.

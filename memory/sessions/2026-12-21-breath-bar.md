# 2026-12-21 Breath bar and drowning

## Made
- Drowning rule in `orvale_core::health` (`Vitals::breathe`): 15 s at Respiration 30 (0.5 s per point), 3 s refill, then
  10% of max health each second (Ward applies, Defense does not). Creative and Spectator never drown. Player state only,
  no app logic beyond calling it (multiplayer habits).
- Breath bar above the mana bar, shown only while not full. Respiration's tooltip updated. Preset `hud_breath`.

## Verified
- `cargo test --release` for `orvale_core`, `terrane_core`, `terrane_app`; release build of game and launcher (Linux).
- Headless capture `hud_breath` (software GPU): bar draws above mana and reads 6/15. The capture pins the value.

- `docs/workflow/input-scripts/breath_drown.input` passes headless: Creative keeps full breath under the sea; Survival
  falls to 0, takes drowning hits (-15 of 148), and refills on land. Added `wait_vitals` and `expect breath` for it.

## Not verified
- The hurt sound and shake, death by drowning, the feel of it in real time. No real GPU, Windows or Mac run here.

## Next
- Nate tunes the numbers after playing.
- Seen while here: `button_frame` returns early (`layout::ENABLED` is false), so `ui_frame` never runs and the
  `hud_health_*` capture pins do nothing.

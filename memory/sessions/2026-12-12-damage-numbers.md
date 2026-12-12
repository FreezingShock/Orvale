# 2026-12-12 Damage numbers rework

## Made
- `crates/terrane_app/src/damage_num.rs`: one painter for floating numbers. Micro 5 at whole font-pixel sizes, 8-way blue-purple outline, stepped pixel pop (large for 0.06 s, then settles), arc that leans to one side, fade over the last 38 %.
- Crit: a four-point pixel star each side (twinkling out of step) and a gold, ember, rose, dusk sweep that slides across the digits; Hit: cream to amber; Hurt (the player's loss): coral to red.
- Creature numbers (`crowd.rs`) and the player's loss label (`hud/mod.rs`) both use it. Creature numbers moved to the foreground layer: on the background layer they were painted but invisible.
- `TERRANE_DAMAGE_LAB=1` still sheet; `docs/workflow/input-scripts/damage_numbers.input`.

## Verified (and how)
- Built release on Linux; `cargo test --release -p terrane_core -p terrane_app` passes (boundary guard included).
- Lab sheet and a live zombie hit under Xvfb + lavapipe: number appears, arcs up and sideways. Shots in /mnt/project-files/damage-numbers/.

## Not verified
- Live crit and live fade/motion at real frame rate (software GPU runs about 1.5 fps and creature time is capped at 0.25 s per frame, so a number lives about 4 frames). Needs a PC or Mac look.
- Not touched on purpose: `creatures/mod.rs`, `frame.rs`, `capture.rs` (PR #1076 owns them), so no capture preset; the lab env var stands in.

## Next
- If Nate wants the numbers longer lived, raise `POPUP_TIME` in `creatures/mod.rs` and `POPUP_SECONDS` in `crowd.rs` after #1076 merges. Heal and armour-blocked variants, and a "Hit" colour per damage type, are open.

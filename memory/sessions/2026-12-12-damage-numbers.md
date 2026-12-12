# 2026-12-12 Damage numbers rework

## Made
- `crates/terrane_app/src/damage_num.rs`: one painter for floating numbers. Micro 5 at whole font-pixel sizes, 8-way blue-purple outline, stepped pixel pop (large for 0.06 s, then settles), arc that leans to one side, fade over the last 38 %.
- Crit: Nate's glyph E007 (crit damage) each side with the same outline and the sweep and vertical gradient applied cell by cell, and a gold, ember, rose, dusk sweep that slides across the digits; Hit: cream to amber; Hurt (the player's loss): coral to red.
- Creature numbers (`crowd.rs`) and the player's loss label (`hud/mod.rs`) both use it. Creature numbers moved to the foreground layer: on the background layer they were painted but invisible.
- `TERRANE_DAMAGE_LAB=1` still sheet (any HUD preset); `docs/workflow/input-scripts/damage_numbers.input`.

## Verified (and how)
- Built release on Linux; `cargo test --release -p terrane_core -p terrane_app` passes (boundary guard included).
- Lab sheet and a live zombie hit under Xvfb + lavapipe: number appears, arcs up and sideways. Shots in /mnt/project-files/damage-numbers/.

## Not verified
- Live crit and live fade/motion at real frame rate (software GPU runs about 1.5 fps and creature time is capped at 0.25 s per frame, so a number lives about 4 frames). Needs a PC or Mac look.
- Capture preset `mob_damage_numbers` (frozen popups at seven ages, a hit row and a crit row; `mob_` prefix is what stages creatures). `POPUP_TIME` 0.9 to 1.2 s (and `POPUP_SECONDS` in crowd.rs).

## Next
- If Nate wants the numbers longer lived, raise `POPUP_TIME` in `creatures/mod.rs` and `POPUP_SECONDS` in `crowd.rs` after #1076 merges. Heal and armour-blocked variants, and a "Hit" colour per damage type, are open.

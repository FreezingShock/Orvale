# 2026-12-17 Four new attributes

Made: Jump Height (green, base 100, new glyph E065), Mana Regen (blue, base 2 = % of Intelligence per second, glyph E004), Pickup Range (gold, base 2 blocks, glyph E02D), Attack Speed (existing, yellow, base 30 = 3 swings a second x10; Swing Speed was merged into it). Registry, icons, colours, profile and tooltips come from the stat table.
Wiring: `Input.jump_scale` (terrane_core, generic) scales jump height; `Vitals::tick_mana` takes the regen; `Hud.pickup_extra` stretches drop and XP orb pull; Swing Speed scales the attack stroke clock, the hand swing and block-break progress.
Verified: orvale_core and terrane_core tests, boundaries guard. 
Not verified: terrane_app does not compile in the cloud (no ALSA); the wiring in app/frame.rs, character.rs, hud was not compiled or seen running. No screenshots yet; needs CI plus a GPU look at Profile and tooltips.
Next: gear and prefixes that carry these stats (none grant them yet), Satiety etc. from the coordinator's list.

Update: Swing Speed merged into Attack Speed (base 10, cap 40, `stats::swing_scale`); gear and food Attack Speed divided by 10. App built in the cloud after tools/setup_linux.sh and the Profile tooltips were captured with `docs/workflow/input-scripts/profile_attributes.input` (software renderer; GPU look still open). Shots: /mnt/project-files/four-attributes/.

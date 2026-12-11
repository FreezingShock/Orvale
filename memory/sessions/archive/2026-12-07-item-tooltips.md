# Session 2026-12-07: item tooltips use the button tooltip plate

## Made
- One shared tooltip plate: `terrane_app::menu::plate::tooltip_plate` (chamfered panel, drop shade, sharp outline, lined inner border). Shrine (button) tooltips, the hotbar/Pack/creative item tooltip (`hud::show_tip`) and the Recipe Book / Collections hover (`orvale_game` book `tooltip`) all draw through it.
- Item tooltips take the rarity tier for outline and inner border. The rarity footer and the tags are chamfered tabs (were sharp rectangles). The old ember tick top-left is gone.
- Shrine tooltip looks the same: before and after shots are pixel-identical.

## Verified (and how)
- `cargo check -p terrane_app -p orvale_game` clean (no new warnings).
- `cargo test --release -p terrane_app -p orvale_game`: all pass (11, 2, 189; 4 ignored). terrane_core not touched, not re-run.
- Captures on Linux under xvfb with lavapipe (software Vulkan): `button_tooltip`, `hud_tip`, `hud_tip_gear`, `hud_tip_tool`, before (origin/main cfc8ba7) and after. Saved to /mnt/project-files/item-tooltips/.

## Not verified
- Recipe Book / Collections hover: `hud_book+tiphead` preset shows no tooltip in either build, so the change there is compiled but not seen.
- Dropped-item hover in the world: not captured.
- Real GPU look (PC run after merge).

## Next
- Find a preset or script input that hovers a Recipe Book slot, to capture that tooltip.

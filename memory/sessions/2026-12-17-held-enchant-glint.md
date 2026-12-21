# Held enchant glint (17 Dec 2026)

## Made
- Enchanted held items (first person and on figures) get a rarity-coloured outline plus a glint shell with a diagonal band sweeping over it.
- `actor.rs`: kind `GLINT` (3.25), `Frame::glint_faces`, `Frame.eye`. `actor.wgsl`: glint branch (pixel-stepped band, base tint, sparkles, time from `sky_time.z`).
- `hud/model.rs`: `enchant_shine` called from `draw_held` and `draw_held_fist`; outline uses the same voxel shell as a drop's rim (`HeldMesh.rim_*`).
- `hud/mod.rs::demo_hold`: `<item>_ench` holds the item with Keenedge V, so `hand_hold_iron_sword_ench_s100` is the capture preset.
- Nate's two .fsh files (Minecraft resource-pack GLSL) were the reference for the look; they hold no outline code of their own, so the outline reuses the existing drop rim.

## Verified
- Release build and `terrane_core` boundaries test pass; actor tests pass.
- Headless (lavapipe) captures of sword, pickaxe, cobble: /mnt/project-files/held-enchant-glint/.

## Not verified
- Real GPU look, band speed, and cost. Third person and mobs holding enchanted items not captured.

## Next
- Tune alpha/speed after Nate sees it on the PC; maybe gate behind a setting.

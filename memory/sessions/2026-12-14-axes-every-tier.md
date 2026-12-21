# Axes for every tier (14 Dec 2026)

## Made
- Axes for tiers 4-8 (Sunbrass, Azure, Glow Steel, Rime, Verdant): `data.rs` rows (3 ingots, 2 logs, 1 sap), own forge head per tier in `item_forge.rs` (AXE now 8 patterns).
- Sweep per tier (existing `sweep_of_tier`, +2 steps past iron): wood 1, stone 2, iron 3.5, Sunbrass 5, Azure 7, Glow Steel 9, Rime 11, Verdant 13.
- Test: every tier has an axe and sweep rises each tier.

## Verified
- `cargo test -p orvale_core` passes (1098). Creative icon sheet captured headless: /mnt/project-files/axes/axes_creative.png; axes sit after the iron axe in the creative list.

## Not verified
- In-hand look and a GPU run. Foraging stats come from the existing axe stat line (Sweep by tier); nothing else added.

## Next
- Shovels and hoes beyond iron share the same gap for shovels.

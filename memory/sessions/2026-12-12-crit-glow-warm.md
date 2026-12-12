# Warm crit glow (12 Dec 2026)

## Made
- PC check of #1114: crit edge glow went muddy olive over grass. Crit glow now an ember tint mixed in, then orange-gold [FF A0 3C] added as light (`Hud::edge_add`, `hud::edge_mesh`). Level-up glow unchanged (plain mix).

## Verified (and how)
- Release build; headless capture `juicy_critglow_10` over grass reads warm orange-gold.

## Not verified
- Real GPU look.

## Next
- PC: `juicy_critglow_10`, `juicy_glow_0`.

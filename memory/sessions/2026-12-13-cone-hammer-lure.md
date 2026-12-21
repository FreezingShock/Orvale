# 2026-12-13 Cone, Hammer and Lure families

## Made
- Second talisman families for the three skills that had one: Pine Cone (Foraging: Foraging Fortune, Chop Power, Foraging Wisdom), Hammer Charm (Mining: Mining Speed, Breaking Power, Mining Wisdom), Lure (Fishing: Fishing Speed, Perfect Chance, Fishing Wisdom, Respiration at rank III). Three ranks each, 3D models, recipes on every rank (theme material spruce log, stone and stick, raw perch and wool; gold ingot at II, glow steel ingot at III).

## Verified
- `cargo test -p orvale_core --lib` (all pass). Models seen only in a CPU voxel preview.

## Not verified
- App build and in-game look (CI is the first full build).

## Next
- Nate to tune numbers; wire `talisman::drop_pool` when the bestiary drops exist.

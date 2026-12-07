# Flowing water pours down before it spreads (7 Dec 2026)

Status: Decided (amends 2026-12-07-flowing-water.md)

- Rule change in `terrane_core/src/fluid.rs`: water that can still fall (air or flowing water under it) gives
  nothing sideways; it pours down first, as in Minecraft. Falling water (amount 8) that lands in water also gives
  nothing sideways, so a fall merges into the pool below. It still spreads once it lands on something solid.
- Why: under the old rule the top of a river fall (and any water with air beside it) fed a 7-wide sheet in the air,
  so touching water near a stepped river filled the banks (848 cells changed in the seed-7 test window, #537).
- Worldgen now generates the settled state: falls are amount 8 with 7 on top (was 4), and a dry bank beside higher
  water is raised to that water's top. Generated rivers are a fixed point of the rule (`tests/river_fluid.rs`).
- A source placed in the air now makes one column and a floor puddle, not a sheet plus a curtain.

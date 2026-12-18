# Garden island raise and deeper underside (18 Dec 2026)
## Made
- Island raised 64 blocks: GROUND_Y 128, ENTRY_Y 131, TOP_Y 214 (snow line now GROUND_Y+44). FLOOR_Y 30, void rescue unchanged (24).
- Underside: depth up to ~90 blocks, more spires, 8-band strata (andesite, calcite, clay, gravel, mossy cobble, dark when deep), glow_stone clusters and moss on faces, moss drips near coast, longer roots.
## Verified
- cargo test -p orvale_core garden (43 pass); slice renders in /mnt/project-files/garden-underside/.
## Not verified
- Not seen in game; light level of glow_stone; chunk/LOD cost of the taller island; saves from the old height.
## Next
- PC capture of the underside; check water falls still line up (garden_water uses GROUND_Y).

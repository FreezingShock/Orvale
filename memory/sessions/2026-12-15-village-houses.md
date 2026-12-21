# 2026-12-15 Village houses overhaul (inside and out)

## Made
- New `crates/orvale_core/src/village/detail.rs`: the detail layer of the nine houses (state blocks, planned once per seed).
- Outside: glass panes in every window, folded-back trapdoor shutters, chimney breasts on cottages, tavern and barn, barrels and hay bales by the doors.
- Roof undersides lined with upside-down stairs of the roof material (`UNDERSIDE_UPHILL` const picks the facing).
- Inside: stone floors (checker cobble/slate smithy, marble/cobble chapel), wool rugs, ceiling log beams with hanging lanterns, tables with stair chairs, pews, bar and kegs, beds, crafting, furnaces, anvil, enchanting table and a job block per house (loom, compost bin, fletching bench, stone saw, whetwheel, map table, lectern), all kept off the way in and reachable (test).
- Banners: coloured wall banners either side of each door with the building's glyph (tavern food, smithy anvil, chapel enchanting, barn farming, cottages by their job). `village::banner_designs` gives the designs, the app adds them on seed load (`add_village_banners`), a saved design wins.
- Capture presets `house_*` in capture.rs; mockups in /mnt/project-files/village-overhaul/houses/.

## Verified (and how)
- orvale_core and terrane_core tests pass (new tests: reachability, bed and job block counts, banner design cells).
- Headless Xvfb + lavapipe captures of all presets seen (not a real GPU).

## Not verified
- Real GPU look; Mac. Villagers actually pathing to the new beds and job blocks in play. Signs (blank) were not hung: sign text lives in a save file.
- Plinth stone brick idea dropped: the coarse-level test needs cobble there.
- Slots of PR #1448 (layout thread): houses keep `HOUSES`; once it lands, re-run the tests, banner columns depend on door-side wall.

## Next
- Banner designs of a broken village banner come back on the next load (or_insert).
- Smithy and the small cottage (wall 3) have no banners; side walls could carry them.

## Follow-up (Nate's comments on house_corner and village_tavern)
- Shutters now lie flat on the front wall beside each window (were swung out and blocked the way).
- Lampposts: stone-brick footing, taller fence post (dy 2-5), slab cap, arm at dy 5, lantern at dy 4. A post needs two blocks of air round it at floor, eave and roof height, so none stands against a house; a post with no clear spot is left out. Test `village_lanterns` updated.

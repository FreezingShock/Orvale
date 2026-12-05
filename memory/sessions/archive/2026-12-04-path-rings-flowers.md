# 2026-12-04: bare rings around trails, six new flowers

Changed
- placement.rs: plants thin out near trails. Between 2.5 and 4.5 blocks from a trail's centre line the chance of a plant rises from 0 to normal (smoothstep, hashed per column). Uses `WorldPlan::trail_distance_within`, so it depends only on the column and the seed (load-order independent). Village paving inside landmarks is not rung: that needs neighbouring blocks, and plants are already excluded inside landmarks.
- sprites.rs: new flowers `cornflower`, `lavender`, `buttercup`, `foxglove`, `clover`, `yarrow` (library now 50 templates); wind sway entries for them.
- Flower mixes: meadow (+cornflower, buttercup, clover, yarrow, lavender), forest (+foxglove, cornflower), autumn (+yarrow), highland (+lavender, yarrow), steppe (+cornflower, yarrow), marsh now has a few flowers (buttercup, yarrow, 15%). Pine forest, desert, snow, beach stay flower-free.
Verified: orvale tests pass (118), placebench 7.9 us/chunk (6.9 before: the trail check), sprite sheet re-rendered at /mnt/project-files/sprites/sprites_full.png.
Not verified: how the ring reads in game; no preset frames a trail (trail positions depend on the seed). PC: walk along a trail in a meadow and check the ring width; look at flower spread in meadow and highland.

# 2026-12-20 Growers' homestead (Garden)

## Made
- `garden_layout/grower_homestead.rs`: bunkhouse (3 beds, chest, lanterns), east lean-to with three compost bins (one job block each) and barrels, fenced kitchen garden (two plots, a pool each, ripe wheat/barley/carrot/potato), lamp posts. Site (24,172) r 10, `Kind::GrowerHome`. Roof undersides: inverted stairs under every roof stair.
- `villagers::garden`: Hallie, Bertram, Wenna stand in the lean-to; Old Fennick retraded to Lorekeeper; new Fletcher Corin (Market role) for the Fletcher thread to home. `Home` + `HOMES` table by name; `own_home` in sim.rs sets claim, bed and anchor at spawn.
- Sim guards for post villagers: never lose their claim to an unnoted chunk, never seek free job blocks, never take a stray bed, never fall back to Wanderer. Garden senses now keep crops, gaps and barrels (frame.rs), so Growers work the rows.
- Audit test now accepts building-plot crops. Test `homes_match_the_building`, `only_the_five_trades_live_in_the_garden`.

## Verified
- cargo test -p orvale_core (1435 pass). snap.sh views of front, yard, lean-to, bunkhouse interior in /mnt/project-files/grower-homestead/.

## Not verified
- The routine itself (walk to bin, reap, deposit, sleep in bed, door opening) has not been run: Linux software render is too slow for a scripted run. Needs a PC run with TERRANE_GROWER_RIPE=1 in the Garden.
- Merge with the Weaver PR (#1737, `post_home`): same POSTS array and `populate_posts`; whichever lands second reconciles. `HOMES` takes priority over a block scan.

## Next
- Fletcher thread homes Corin; Cook and Lorekeeper threads add their lines to `HOMES`.

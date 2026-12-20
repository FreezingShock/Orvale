# Garden Cook's kitchen (20 Dec 2026)

## Made
- `garden_layout/cookhouse.rs` (new, `Kind::Cookhouse`, site (-66, 188), r 11.5; one line each in `buildings.rs` and the
  `mod.rs` test): Isabel's house, 9 by 7, stone footing, plank walls on trunk posts, thatch gable with stair undersides,
  chimney. Inside along the back wall: lit furnace (hearth), smoker, cutting board (her trade's block), two barrels, chest;
  a table with two seats under a hanging lantern; an orange bed on the east side. South door and an east back door
  (spruce, closed), glass windows, lamp posts at both doors. Yard east: long table with slab benches, barrel stack, hay,
  lamp post. Kitchen garden west: fenced bed of ripe carrots and potatoes (on `dirt`, not tilled, so the bare-tilled audit
  is untouched).
- Routine: `sim::claim_for_posts` lets a Garden post villager with a trade claim the nearest block of that trade within
  `CLAIM_RANGE` (Cook: cutting board). The existing think loop then does the rest: walks to it, works by day, idles and
  potters round it, takes the nearest bed after dusk (`claims`) and sleeps. She keeps her trade (unlike a Wanderer).
  One call added in `Villagers::update`.
- Isabel's post moved from the arrival green (6, 161) to her doorstep (-66, 192). The Market role and talk are unchanged.
- Test `a_posted_cook_works_at_her_board_by_day_and_sleeps_at_night` (work at the board, not the smelter's block, then
  sleep in a bed at night). The post-on-open-ground test now also accepts `Zone::Building` (her doorstep).

## Verified (and how)
- `cargo test --release -p orvale_core` full lib: all pass (the Garden audits, including trees, paths, water,
  ground and registry names, run with the site). Game built `-p orvale_game` on Linux.
- Headless lavapipe: /mnt/project-files/garden-cook/ (front, inside, garden, wide).

## Not verified
- Isabel walking the route in the real game: her work/sleep is covered by the sim test with fake stations and beds, not by
  a run in the Garden (the mesher must note the placed blocks; Garden posts do not populate headless). Needs a PC run.
- Doors open for her (the existing door logic is used, never seen here). No GPU or Mac run. Barrels and chest are
  decoration (she does not stock them yet).

## Next
- Barrel and chest use (stock), a smoker/furnace job loop, a market table for selling at the yard, Isabel's dialogue
  about her kitchen.
- Site is 66 blocks west of the arrival green; if Nate wants her nearer, a site east of the green costs 1 to 5 trees
  and fails `trees_grow_everywhere_they_should` (needs more than 430).

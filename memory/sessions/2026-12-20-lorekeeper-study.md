# The Lorekeeper's study (20 Dec 2026)

## Made
- `garden_layout/study.rs` (own file): Old Fennick's house, site (49, 178) r 10, far east of the wild strip (the first site at (16, 176) overlapped the Grower homestead), door south. Pure
  function of (dx, dy, dz) like the barns. Room 9 x 7: back wall of bookshelves three high, the lectern (work block)
  in front facing south, west hearth (`furnace_lit_e`) under a stone chimney with an armchair, east wall enchanting
  table + shelves + a purple bed (`purple_bed_4` foot / `_5` head, facing south) + chest (`chest_w`), a reading desk
  with three seats, red/purple rug, tie beams with hanging lanterns, glass windows, gable roof of plank stairs with an
  upside-down stair under every one (Nate's rule). Yard: cobble path, porch + yard lantern posts, two benches facing
  the path, sundial, flower beds, hedges. Registered with one `Kind::Study` line in `buildings.rs` (+ `mod.rs` door row).
- New block `bookshelf` (`garden_blocks.rs`, model, full cube, books on all four sides, no facing): recipe 6 planks +
  3 paper (Carpentry in the recipe viewer).
- Routine: Fennick has a `garden::HOMES` line (the Grower PR 1738 mechanism: lectern and bed fixed per name; my own distance rule was dropped).
  his trade within `POST_HOME` (12) of his post and keeps it; Garden folk never give up the trade or revert to
  Wanderer when a player blocks the way or the block breaks. Beds: a post villager only takes a bed within `POST_HOME`
  of his post (so the plaza folk do not climb into his bed). `frame.rs`: the Garden now keeps `stations` and `beds` in
  `Senses` (still clears crops, gaps, barrels).
- Fennick: post moved to the study yard (16, 182), `Job::Lorekeeper`, `Temper::Potter`. Day: walks in, works the
  lectern (Peruse), now and then a few steps in the yard; night: walks to his bed and sleeps. Quest/story talk is
  unchanged (same `Role::Story`, same post index). As a Lorekeeper he now also has a shop.

## Verified (and how)
- `cargo test --release -p orvale_core -p terrane_core`: all green, including the garden audits (buildings touch the
  ground, nothing in water, props on ground), the new `study::tests` (door open, bed halves and a free cell beside
  them, every directional block's name read back, roof stair facing + underside, nothing floats) and
  `a_garden_lorekeeper_works_his_lectern_by_day_and_sleeps_in_his_own_bed` (flat test world: claims the lectern,
  works, sleeps in his own bed, the far Grower does not take it).
- Headless captures (`tools/snap.sh`, DIM=garden): `/mnt/project-files/lorekeeper-study/` exterior, yard, interior
  views. Fennick is standing in the doorway in `ext_south.png`.

## Not verified
- Live play on a GPU: the walk-in, the work loop at the lectern and the night walk to bed were only seen in the
  unit test, not on screen (headless villagers do not walk in the capture). Pathing through the 2-high doorway in the
  real Garden world is untested; the bed pillow end and lectern desk were read from names, not seen from the side.
- The yard path now runs west along z 187 to the green (`study::walk`); seen only through tests, one capture was inside foliage.

## Next
- Join the yard path to the avenue; PC run of the daily routine (work, idle, sleep) once the sibling trades land.
- Other trades' houses can reuse the claim rule: give a post a trade job and put its workstation and bed near it.

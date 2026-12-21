# Tall-fall splash (18 Dec 2026)

## Made
- Fall foot sat one block too high: `water::fall_feet` added a cell to a plane the mesher already stores (`foot` = base of the lowest falling cell). Spray and foam now start on the flat water where the sheet lands. Ramp steps encode their plane the same way (`y - 1`). `TERRANE_FALL_FOOT=old` restores the old height.
- Falls taller than a chunk (32 blocks) were cut at the chunk border: a run is counted per chunk, so the foot got a stub height (or none under 3 cells), weakening the effects. `Mesh::water_falls` now flags pieces (`FALL_TOP_OPEN` bit 26, `FALL_BOTTOM_OPEN` bit 27), and `water::falls_near` adds them into one fall with the whole height (`fall_height_in`). Applies to any natural fall straddling a chunk border, not only huge ones.
- `fallprobe` bin: drop histogram, tallest drops, `map` of water levels. Natural single drops are 2-7 blocks; tall falls are staircases of 2-6 block steps.

## Verified
- `cargo test --release -p terrane_core` and `terrane_app --lib water` pass (new tests: flagged pieces in mesh.rs, summed height in water.rs). Headless lavapipe captures seed 7 at -261,238 (6-block drop), before/after in /mnt/project-files/waterfall-tall/: foam now at the pool line.

## Not verified
- A chunk-straddling fall was only unit-tested, not seen. Real GPU look and frame cost (the new code runs per near fall only, a few map lookups). Staircase cascades still throw foam at every step's landing.

## Next
- PC check; Nate's call on bigger foam for tall falls (disc radius and spray speed still do not grow with height).

## Pass 2
- Foam disc, puff size and lift, spray speed and push, mist disc, size and rise now grow with the whole fall's height (g = height/6 clamped 1 to 2.2; foam disc 0.8x to 2x). Each staircase step still throws by its own drop. A 6-block drop is unchanged.
- Garden: its rim falls (`underside.rs` FALL_DIRS) are water columns running down the island's underside into the void with no pool, so there is no landing water for foam; my two attempts at a DIM=garden capture only showed the underside from below. Not captured.

## Pass 3 (Nate: particles outside the waterfall, not submerged)
- Foam, spray and mist were centred in the sheet's own cell, so half of them sat inside the translucent water. Mesher now stores which sides of the lowest falling cell are open air (bits 28-31); `falls_near` moves the throw point out that way by 0.6 + 0.75 x height scale (blocks). Ramp steps have no direction and stay put. Capture -261,238 (after_outside_s2.png): foam in front of the sheet on the pool.

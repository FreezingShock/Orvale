# Chunks unloading while farming: headless check (14 Dec 2026)

## Made
- Stream-check scenarios `farm`, `farmwalk` and `walk` (`crates/terrane_app/src/stream_check.rs`). `farm_step` sends the real world thread one edit every 0.2 s on a 6 x 6 patch under the camera: place dirt, till, sow, fertilize x3, break (straddles the chunk boundary at x = 0 and z = 0). `walk` is the same zigzag with no edits (baseline).
- `TERRANE_WORLD_MB=<n>` sets the chunk budget directly (`memory.rs`), to run an 8 GB Mac's 192 MB on any machine.

## Verified (cloud box, llvmpipe, seed 7, view 12 x 5 levels, `TERRANE_NO_GEN_CACHE=1`)
- `farm` standing still, 50 s: 519 remeshes, drops 0, wanted-drops 0, holes 0 (also with `TERRANE_WORLD_MB=192`: 504 remeshes, and 24: 542 remeshes, all 0 drops/holes).
- `farmwalk` (edits while walking 24 blocks each way, 60 s): 2043 remeshes, drops 1660, wanted-drops 290, holes 0. `walk` baseline with no edits: drops 1660, wanted-drops 427, holes 0. Edits add no drops.
- A real-game scripted run (`farming_crops.input`) never left the title screen under software GL (about 3 fps), so it shows nothing.

## Not verified
- Nate's symptom is NOT reproduced. Not covered: real GPU drawing, the app-side `Msg::Drop`/collision/light/props handling, water upload, lazy cards, Mac itself. This check cannot see a chunk that is present in the pool but drawn wrong.

## Next
- Nate (or a Mac session) to say what "unload" looks like: whole ground missing, plants or leaves vanishing, or a flicker. Then run with `TERRANE_CHUNK_LOG` and `TERRANE_STREAM_LOG=1` on the Mac while farming.

## Second pass: long real-game session (same day)
- Why the first scripted run stalled on the title: settings must be at `<cfg>/orvale/settings.txt` (not `<cfg>/settings.txt`), and the title needs a 12 s wait before PLAY (bed_sleep.input says so).
- Made `docs/workflow/input-scripts/chunk_unload_hunt.input` + `tools/chunk_unload_hunt.sh`: about 11 minutes of real play on lavapipe: 3 walk legs, 3 farm cycles (hoe, seeds, 8 fertilizer, harvest), 60 s idle, chest/door clicks, 6 place/break rounds, midnight, 90 s idle, 30 s sprint. After each part: `expect holes 0`, `expect replays 0`, a shot.
- Verified: both runs finished: 18/18 holes 0 and 17/17 replays 0 PASS, 0 "stream: hole opened" lines, in `TERRANE_STREAM_LOG`. Frames (/mnt/project-files/chunk-unload-hunt/) show no missing ground. The camera ended up in third person, so frames show the figure more than ground.
- Not verified: the Mac, a real GPU, bed sleep (item name `red_bed` unconfirmed), door and chest opening (clicks sent, no state expect).

## Third pass: script fixed to really farm (PC feedback)
- PC run showed the first script barely farmed (walls, a villager at the farm cell). Now: `nobody`, `stand` before every tool use, teleport legs (`/tp 60 75 60`) instead of key walks, and checks `expect aimed tilled_dirt` and `expect count orvale:wheat_seeds 15`.
- Cloud rerun: 45 PASS, 0 FAIL; the cell is tilled, a seed is spent, the wheat grows, harvest aims at tilled dirt. 0 holes, 0 replays. One `/tp` fall took the hp to 0 once (respawned), the leg height is now 75.

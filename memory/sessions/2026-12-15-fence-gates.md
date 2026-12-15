# Fence gates for every wood (15 Dec 2026)

## Made
- `orvale_core/src/fence_gates.rs`: 9 woods x 12 states (4 shut: axis x hinge end; 8 open: plus the side the leaf stands on). `blocks::FENCE_GATES`, ids last of all (after the villager job blocks). State 0 is the item; the rest break into it (`base_override`), `variants::family_key` and `creative::is_item` know them.
- Art in code: fence-style posts at both ends, leaf with two rails, brace, iron straps; a latch arm with a brass catch on the far post. Open leaf is the shut leaf turned a quarter about the hinge post (clipped to the cell by design: the leaf is 6 voxels so it never overflows).
- Joins: `carpentry::connections` runs a rail (fence or wall) to a gate only along the gate's axis (`fence_gates::joins`). Walls keep their post-at-ends rule, so a wall run ends in a post beside the gate's post.
- Swing: right click queues two `terrane_core::swing::Swing`s for the cell (posts at rest, leaf turning about the hinge) via `door_edits::queue`; the world holds the new state at once. Opens away from the player. Reuses the door sounds. Soft collider so a gate shutting on a body never traps it.
- Villagers: `creatures::World::gate`, `sim::doors` opens a shut gate across their path and shuts it behind (shape 255 marks a gate in `opened`). `blocks_mobs` treats gates like doors.
- Recipe: 2 planks + 4 sticks -> 1 gate. Creative order: after the fence (pieces renumbered, door 7, trapdoor 8, sign 9, leaves 10).
- Carpentry lab: six gates in the runs and walls, views `carpentry_lab_gates`, `_gate_ring`, `_gate_wall`. Shots in /mnt/project-files/fence-gates/.

## Verified
- `cargo test --release -p orvale_core -p terrane_app -p terrane_core`: pass (1179 core tests incl. 6 new gate tests: state round trip, art spans the cell, leaf turns onto its open pose, rail axis rule, opens away from player).
- Headless (lavapipe) captures of the lab: gates sit between fence posts, wall runs end in a post at the gate, open gate stands across.

## Not verified
- The swing animation running (headless captures are stills); real GPU look; sound feel; villagers actually walking through a gate; survival pickup/drop.
- Open gate collision is the hinge post and leaf only (one box), so the latch post of an open gate has no body collision.
- Gate placed straight on a wall side: no wall-top height match (the gate is a fence height).

## Next
- Farms thread: fence the village fields and use `fence_gates::gate_id(wood, 0)` (x axis) or `gate_id(wood, 2)` (z axis) as the entrance.
- Scripted input check for placing and spamming a gate (like `door_swing.input`) on the PC.

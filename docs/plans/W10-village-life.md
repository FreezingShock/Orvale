# W10: Village life: three small details

Wave 3. Goal: the spawn village feels lived in, with three cheap details, all deterministic and none on the per-frame
path.

## Owns
- `crates/orvale/src/village.rs`
- `crates/orvale/src/village_life.rs` (new)

## Read first
`docs/game/VILLAGE.md`, `docs/engine/FINE_VOXELS.md` (props are fine voxels), `docs/game/FOLIAGE.md`.

## Proposed three (Nate confirms or swaps, roadmap section 6)
1. **Chimney smoke:** a small puff of fine voxels rising from each chimney on the village roofs, one puff per 2 seconds, from
   a seeded phase per chimney.
2. **Lantern flicker:** the lanterns at dusk change brightness on a seeded sine, not a random jitter.
3. **Bird on the cairn:** one fixed bird prop on the plaza cairn that does not move.

## Steps
1. Find the chimney, lantern and cairn positions in `village.rs`. Write them in the log.
2. Add `village_life.rs` with a function that returns the list of fine-voxel props for a given time. Pure data, no state.
3. Call it from the place props are already drawn (read `terrane_props` usage in `village.rs`; do not edit `terrane_props`).
4. Test: the positions are the same for the same seed; the count of props is fixed per village.
5. Bench: `propbench` before and after. The added cost must be under 0.1 ms per frame in the log.

## Tests
- `cargo test --release -p orvale village`
- `cargo test --release -p orvale` (the world digests must not change: these are props, not terrain)

## Capture
`village_windows`, `night_village`, `noon_village`, `plaza`. Look at each PNG. The lantern flicker only shows at night.

## Done when
The three details are in, `propbench` shows the cost, and the captures are checked.

## Not in scope
Villagers and NPC movement (a bigger plan). Leaves (their own thread). Sound (W08).

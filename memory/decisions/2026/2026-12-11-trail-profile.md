# Trails follow a smoothed height profile and are cut where too steep (11 Dec 2026)

Status: Decided

- Nathan asked for world paths that are walkable everywhere without jumps, that follow the terrain's shape, and that end
  cleanly where the ground is too steep and pick up again further on. Slabs and stairs were asked for too; see Not done.
- Each trail is sampled every block. Its profile is the raw terrain averaged over 6 blocks either side, then limited to
  0.34 blocks of climb per block (both directions). The profile depends only on the seed and the route (`plan.rs`).
- Ground within 8 blocks of a walkable trail is pulled to the profile (`terrain.rs`), full strength inside 8 blocks,
  fading to the terrain by 12. Path tiles are never mixed with raw ground.
- A trail is cut where the raw ground sits more than 2.5 blocks from the profile, where the profile is under the sea,
  and where two parts of the route fold back within 6 blocks at heights more than 1 block apart (a switchback).
  Walkable runs shorter than 10 blocks are dropped. A cut trail has no path and no profile, so it fades to grass.
- Where two legs pass close, their heights are blended over a 3-block band, so the ground never jumps between legs.
- Index segments are 4 blocks long (`SEG_BLOCKS`). Generation cost is unchanged (see the PR).
- Path coverage on trail samples, seeds 7, 2026, 1, 42: 19, 23, 22, 20% before; 19, 19, 22, 16% after. Paths are not
  filled in on steep ground, and no cairn marks the cut ends (not built).

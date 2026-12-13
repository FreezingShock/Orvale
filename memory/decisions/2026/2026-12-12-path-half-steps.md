# Path half steps: a path slab where the profile sits on a half block (12 Dec 2026)

Status: Decided

- Nathan asked (12 Dec) for slabs and stairs on world paths, matching the path's own block, facing the way the terrain
  slopes, with easy walking and gradual height changes. This is the slab half; stairs follow in their own PR.
- A path column whose profile sits half a block or more above a whole block is one block taller and shows `path_slab`
  on its top (`Palette::path_slab`, set in `terrain.rs`, carried in `Column::cover`, which is never set on a trail).
- The profile climbs at most 0.25 blocks per block (was 0.34), so a full block of rise takes four blocks of path.
- The path exists only within 3 blocks of the trail's centre line (`trail::PULL_FULL`), where the ground is exactly the
  profile. The pull fades from 3 to 9 blocks (was 3 to 12). Reason: #980's test only walked the centre line, and side
  by side path tiles could still differ by 2 blocks; the adjacency test (`tests/trail_profile.rs`) now covers every
  touching pair within 6 blocks of the trail and has no violations on seeds 7, 2026, 1 and 42.
- Two legs of a trail passing close have their heights averaged over a 6-block band (`SOFT_BAND`), so the ground never
  jumps between them.
- Seams: a coarse level-1 edge cell now takes the middle of its four fine tops (counting a half step as one block
  higher), not their mean. Any value between the two middle tops gives the least total difference from the fine
  columns, so it is never worse than the mean. Totals 742, 2567, 730 against limits 745, 2600, 745.
- Not done: stairs, cairns at cut ends, landmark skirts in the profile (adding them raised the seam totals by about
  250 on seed 7).

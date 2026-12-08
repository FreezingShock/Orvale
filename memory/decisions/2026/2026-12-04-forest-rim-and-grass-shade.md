# Forest rim thins into bushes and saplings; ground grass gets soft shade patches

Status: Decided

**Decided** (4 Dec 2026, "Add grass variation and soft forest edges").

**Why:** Nathan approved making the spawn view more beautiful. The grass was one flat tone, and forests stopped at a
hard line. The rules below are pure functions of the seed and the column, so load order does not matter.

**What was decided**

- **Forest rim.** Forest, autumn and pine forest tree density is multiplied by `smoothstep(0.445, 0.50, moist)`, the
  same moisture field that draws the forest line. The woods thin across that band instead of stopping at the biome
  edge. Inside a wood (moisture above 0.50) nothing changes.
- **Lone trees at the meadow edge.** Meadow density gains up to 0.10 where moisture is 0.34 to 0.45, next to a wood.
- **Bushes and saplings.** New species `Bush` (round shrub on a one- or two-block stub) and `Sapling` (thin stem with a
  small tuft). A broadleaf tree (oak, birch, maple, acacia) becomes one with probability `tree::small_share(density)`,
  which is 0.6 at density 0.15 or less, falling to 0 at 0.45. Only the column's own density is read.
- **Ground grass shade.** `Column.grass` gets three things, all multiples of the biome's own colour, so leaves that
  share it still match the ground: a slow patch field (about plus or minus 5%), a finer field (about plus or minus 1%),
  and a litter darkening of up to 6% under dense woods. Meadow gets soft wheat-toned drifts (up to 12% toward
  `Block::Wheat`, only in open meadow).
- **Not done here:** flower plants (the wildflower drifts are colour only). Plant placement and sprites belong to the
  placement and sprite threads.

**Alternatives considered**

- Widening the moisture band to 0.44 to 0.56 cut forest density by about 37%. Too much. The narrower band cuts it by
  about 20% on average, and the interior is unchanged.
- Per-block colour noise was rejected: `Canvas` jitter already exists in the mesher, and the grass corners are averaged
  per column, so a per-column field is the cheap, smooth option.

**Tests:** `every_species_grows_within_its_reach_and_is_stable` now allows bushes and saplings a smaller trunk and
crown (1 wood block, 8 leaves) than the full species (4 and 15).

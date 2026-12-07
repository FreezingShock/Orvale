# Rivers as a drainage network (7 Dec 2026)

Status: Decided (supersedes the river lines and level envelope in 2026-12-07-stepped-rivers.md and
2026-12-07-landforms-and-rivers.md; the 2-block steps, falls and fluid rules stand)

- Why: Nathan sent four screenshots of unnatural water (7 Dec): a "water icicle" pillar in a spruce forest, canals
  crossing at right angles, parallel river pairs, strips on terrace edges, blobby floods with small round ponds, and a
  white rim round every lake. Causes found:
  - Rivers were zero lines of a noise field. Where the field went flat, the one Newton step for the middle line read
    the water level hundreds of blocks away, so neighbouring columns held water at 103 and 77 (seed 2026), the icicle.
  - Every column within a valley's reach (up to about 240 blocks) took the river's level, so any dip there flooded:
    the blobs, ponds, terrace strips and parallel bands.
  - Streams and great rivers were two separate fields and crossed; noise lines close into rings.
  - Shore foam ran on every water surface, not only the sea.
- Decision: rivers come from a drainage network on the land's own coarse height (`rivernet.rs`). Water runs downhill
  node to node, shallow pits spill over their rim, deep pits and big spill hollows hold lakes, and tributaries join at
  nodes. Levels never rise downstream. Water stands only in channels and lakes, with levees beside channels. Foam only
  at sea level. Wet lowland pools fewer and broader.
- Cost: no change (33.43G to 33.34G instructions on the seed-7 view).
- Guard: `tests/water_banks.rs`.

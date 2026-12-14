# 14 Dec 2026: leaves fall when a tree is felled

## Made
- When the last log of a connected piece comes down (hit or Sweep), `worker.rs::orphan_leaves` finds the natural leaves no log holds (a log within 6 leaf steps, 26-neighbour) and drops them outward, 35 ms per block of distance (`leaf_q`, `Msg::LeafFell`): break burst, a rustle on 1 in 6, and a sapling roll.
- Leaves the player placed (`World::is_edited`) never fall and hold nothing.
- Sapling chance per leaf is 1 in 10 (`loot::leaf_sapling`, was 1 in 4). It was also given twice (main drop and bonus); the bonus copy is gone.
- Search runs once per felled tree, bounded at 4000 leaves; nothing per frame.

## Verified (and how)
- `cargo test -p orvale_core loot`, `-p terrane_app leaf_fall` (generated tree on seed 5, placed leaf stays), boundaries test: pass.

## Not verified
- Not seen running (no capture, no GPU). No bench of the break path; cost is one bounded search per felled tree.
- A leaf held by a neighbouring tree's log stays (by design).

## Next
- Sapling item per tree species (parallel thread): map leaf to species in `leaf_sapling`. Look pass on PC.

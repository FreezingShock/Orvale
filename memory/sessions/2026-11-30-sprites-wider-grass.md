# 2026-11-30: grass and wheat cover the whole block face (thread `claude/project-thread-dhnibq`)

## Made
- `sprites.rs`: `grass_tall`, `grass_short`, `grass_dry` and `wheat` now scatter blades over the full 10 x 10 face
  Densities: tall 70%, short 80%, dry 65%, wheat 44% (the 6,000-vertex budget caps wheat; higher density breaks the budget test).
  (`meadow` helper, deterministic by seed, taller in clumps) instead of a tuft in the middle. Fern, bracken and reeds unchanged.

## Verified
- `cargo test --release -p orvale`: 18 pass (vertex budget under 6,000 still holds). Looked at the re-rendered sheet.

## Not verified
- Not seen in the game. Blades reach the block edge, so neighbouring blocks may look slightly regular where they meet.

## Next
- Reeds could be widened the same way if wanted.

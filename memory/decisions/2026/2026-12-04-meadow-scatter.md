# Open meadows get a base scatter of lone trees and bushes; grass patches get stronger

Status: Decided

**Decided** (4 Dec 2026, follow-up to "Forest rim thins into bushes and saplings").

**Why:** Nathan said the spawn view still had too much blank meadow. The coordinator asked for the change everywhere,
not only near spawn.

**What was decided**
- Open meadow base tree density: 0.12 becomes 0.16. This applies across all meadow, scattered. The grove field and
  the rim boost stay as they were. The species still follow `tree::choose` and `small_share`, so most scatter is
  bushes and saplings.
- Ground grass patch factor: 0.45 becomes 0.70 (about plus or minus 8%). Still a multiple of the biome colour, so
  leaves that share it still match the ground.

**Not decided here**
- Tall grass and flower clumps (`crates/orvale/src/placement.rs`) stay with the sprites thread. Its recorded
  measurement says meadow is already about 52% planted, so this increment does not thicken it.

**Alternatives considered**
- Clustered trees in meadow via a new group field: more code and more bench cost for a visual gain we have not
  seen on the GPU yet. Left for a follow-up.

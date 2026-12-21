# Leaves drop from the canopy, birds removed

Status: accepted (Nate's ask, 15 Dec 2026, thread "Add falling leaves from every tree").

- Birds are removed from ambient life. They are no longer in `KINDS`; their code stays unreachable until deleted.
- Random leaves that fell from the empty sky are removed the same way (`Kind::Leaf`).
- A leaf now falls only from a canopy block in a dense cluster (14 or more of 26 neighbours are leaves). About 6% of
  tries from such a block drop a flake, in the block's own colour, shaped by species (cherry, maple, plain leaf).
- Flakes are `terrane_core::particles` on the one wind field, spawned near the player (within 10 blocks of the eye).
- The world samples four times a second (`Cmd::Fall`). `TERRANE_LEAF_FALL=off` turns the feature off.
- TERRANE_PETALS was never in the code, so the cherry petal is this system's cherry species; no separate toggle.

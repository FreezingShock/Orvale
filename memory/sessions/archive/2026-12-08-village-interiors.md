---
name: village-interiors
description: Session 8 Dec 2026: village V5, furnished interiors by house use.
---
# Session: village overhaul V5 (8 Dec 2026)

## Made
- `Use`, `use_of`, `interior` in `village.rs`; unit test; VILLAGE.md section.

## Verified
- Unit test. ASCII block slices of cottage, tavern, chapel from the generator (in the PR). Bench `surface`+`block` 121x121: 17.7/17.8/17.7 ms before, 18.0/18.1/18.2 after.

## Not verified
- No rendered picture of an interior (the doorway view is too tight; needs a roofless cutaway preset). GPU look.

## Next
- Tavern staircase and stair/slab furniture, stair roofs (V4), trail gate hook (V2b), ground arrival (V6).

# Keep grass dense and make it cheap, not thin

Status: Decided

**Status: Decided** (5 Dec 2026, Nathan: "i like alot of grass though"). From `docs/plans/world-immersion.md` G1 and G2.

**Why:** The grass spec's thinning targets (meadow 22 to 28 percent cover) would remove grass Nathan likes. The cost is the
real problem, so the fix is in how grass is drawn, not how much of it there is.

**What is decided**
- Density rules in `placement.rs` stay as they are.
- Beyond about 40 blocks, grass is baked into the chunk mesh as cross quads (G2), not instanced per tuft.
- Budgets are in G2 of the plan and are not yet measured.

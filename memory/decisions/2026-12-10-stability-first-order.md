# Order of work: stability gate, then entities, then underground

Status: Decided (Nate, 10 Dec 2026, relayed by the coordinator).

- Order: refine and polish what exists; then the stable render and streaming gate; then entities and creatures
  (fine-voxel critters, perf-budgeted, behind toggles); then underground (likely one Deepdelve landmark, see PR #955).
- Rule: performance never drops when a feature is added. Bench before and after; perf work behind toggles.
- Where it lives: docs/game/PRIORITIES.md (the gate table and ranked bug list). Pointers in CLAUDE.md and WORKFLOW.md.
- Open inside the decision: the 1 s map-feed limit and the 5% frame-time band are proposals, awaiting Nate.

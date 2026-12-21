# Garden window sills use flower pots (21 Dec 2026)
## Made
- `kit::flower_box` (cookhouse, weaver) and the barn window sills now put a `potted_*` block on the plank sill instead of a loose flower on a block. Audit allows `potted_*` above path cells.
## Verified
- `cargo test --release -p orvale_core garden`: 94 passed (includes the Garden audit).
## Not verified
- Not seen running: no snap.sh capture (no game build in the cloud box), so pot size and look on the sills are unchecked. No GPU check.
## Next
- Pots on porches, yards and the plaza (study yard beds, village plaza); capture with `tools/snap.sh DIM=garden`.

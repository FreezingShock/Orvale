# Garden window sills use flower pots (21 Dec 2026)
## Made
- Study yard: two potted plants on the front bed corners.
- `kit::flower_box` (cookhouse, weaver) and the barn window sills now put a `potted_*` block on the plank sill instead of a loose flower on a block. Audit allows `potted_*` above path cells.
## Verified
- `cargo test --release -p orvale_core garden`: 94 passed (includes the Garden audit).
## Not verified
- Study yard pots seen in a headless capture (look good). Window sills at the weaver are hidden behind dye cloth; cookhouse and barn sills not captured. No GPU check.
## Next
- Plaza and porch pots; sill captures.

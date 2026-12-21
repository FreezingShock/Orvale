# Garden window sills use flower pots (21 Dec 2026)
## Made
- Plaza: four potted plants on the paving beside the lanterns (palette::POTS). Seen only at a distance in one capture.
- Barn doors: potted sunflower and lavender beside the porch; grower homestead sunflowers are potted. Every other Garden flower now stands on ground (audit: no flower sits on a non-ground block). Sills seen on cookhouse, great barn and barn in captures.
- Study yard: two potted plants on the front bed corners.
- `kit::flower_box` (cookhouse, weaver) and the barn window sills now put a `potted_*` block on the plank sill instead of a loose flower on a block. Audit allows `potted_*` above path cells.
## Verified
- `cargo test --release -p orvale_core garden`: 94 passed (includes the Garden audit).
## Not verified
- Study yard pots seen in a headless capture (look good). Window sills at the weaver are hidden behind dye cloth; cookhouse and barn sills not captured. No GPU check.
## Next
- Plaza and porch pots; sill captures.

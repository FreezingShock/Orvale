# 2026-12-21 Paddock stocking, pool edge
## Made
- `spawn_pens` puts farm animals only on the pen's own floor and tries up to 64 spots, so none starts on the shade roof, hay or trough
  and none is left out. Before, one Garden pig started on the lean-to roof.
- Plunge pool outline swells and dips, and moss reaches the cliff behind it.
- `tools/snap.sh` header says that creatures show only in views named `pens...`.
## Verified
- `cargo test --release -p orvale_core`, with the new test `a_pen_stocks_everyone_on_its_floor_and_never_on_the_roof_or_hay`.
- Headless captures: paddock from two sides, pool from four.
## Not verified
- PC/GPU. A live walk up to the paddock: by the code, animals stock within a second once the player is within 88 blocks and the ground is loaded.
## Next
- PC poses (DIM=garden): pens_front -60 138 104 at -60 133 91; pens_side -48 140 100 at -60 133 91; pool top 0 190 -108 at -1 160 -112.

# 2026-11-30: glass block and glass quads (S3)

**Changed**
- `block.rs`: `Block::Glass` appended last (byte 33), `GLASS` const, one `COLORS` entry `[184,206,224]` (pale blue-grey), array now 34 long. The roadmap said 32; the table was already 33.
- `mesh.rs`: glass faces go to `Mesh.glass`, greedy-merged per block and plane. Glass-to-glass hidden; glass against air, water, solid or leaf shown. Solid faces against glass are now drawn (otherwise the pane would show a hole). Water faces are unchanged; water draws after glass.
- `bench.rs`: the render-budget counts now fill `cutout` and `glass` from the mesh (S2 left them at 0).
- Tests: single pane = 2 big quads, glass cube interior = 0 (6 quads), glass beside stone and water.

**Verified:** `cargo test --release -p terrane_core` passes; `cargo fmt` clean.
**Also:** `cargo build --release -p terrane_app` succeeds.
**Not verified:** rendering, not seen running. Nothing draws `glass` yet (S5). Nothing places glass in worldgen, so bench glass count is 0.

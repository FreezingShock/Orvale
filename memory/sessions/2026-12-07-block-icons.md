# Session 7 Dec 2026: block icons and held blocks match the world art

## Made
- `terrane_core/src/art_paint.rs`: Rust port of the block shader's 24 patterns (`pattern`, `pattern_mean`, `surface`),
  the `apcg` hash, and `glass()` for the pane rim and glints.
- `orvale_core/src/item_look.rs`: `texel_pieces` paints each cube face as 1/16-block plates; `cube_pieces` uses it for
  every patterned or glass cube. Hand-drawn grass, log, ore, lamp, brick and plank models removed. Leaves unchanged.
- Corner ownership: top and bottom own the corners; z faces leave outer columns to x faces.
- Tests: world-art equality per texel for every patterned or glass cube, shader pattern numbers, art_paint behaviour.
- `docs/game/BLOCK_ART.md` and decision `memory/decisions/2026/2026-12-07-block-icons-world-art.md`.

## Verified (and how)
- `cargo test --release -p terrane_core`: 222 pass, boundary guard passes.
- `cargo test --release -p orvale_core`: 514 pass.
- Headless captures (xvfb, Linux, mesa llvmpipe): `preset:hand_hold_*` for stone, coal ore, trunk, birch, chest, before
  (origin/main) and after. The after shot of coal ore shows the world's rock texture and ore flecks.
- Creative menu (`creative_menu.input`, before and after): sand, brick and grass tiles changed to the world patterns.
- Screenshots: /mnt/project-files/block-icons/ (creative_open_*, held_*_before/after).

## Not verified
- Not seen on a GPU. Captures are headless llvmpipe. The PC GPU check must look at held blocks and the creative grid.
- Held models: a patterned block can have up to 1,290 plates (brick); the held model is pushed every frame, so
  held frame cost is not benched yet. A cached held mesh (like `DropMesh`) is the fix if the bench shows a cost.
- Icons and held models show a block at cell 0,0,0. The world varies patterns per cell; a cube's icon shows one of them.
- Leaves still use the tuft model in the bag and hand, not the world's holed leaves.

## Next
- Bench held-block frame cost (`propbench` or a frame log with a held brick) and cache the held mesh if it costs.
- Decide whether leaves should get a holed icon.

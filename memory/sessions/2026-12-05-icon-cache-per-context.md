# Session: Oak Axe showed a tree icon (5 Dec 2026)

## Made
- Item icons were cached in a process-wide map (`ICONS` in `hud/model.rs`) and reused across egui contexts. Each egui
  context has its own texture ids, so a handle made in one context can name a different texture in another. The Oak
  Axe got a sapling's texture this way. The bake was correct: the same function gives the right axe picture when run
  alone (`TERRANE_ICON_SHEET`), and the texture data was right when logged.
- The handle now lives in the egui context's temp data (`ctx.data_mut`), keyed by the item. Every context keeps its own.

## Verified
- Headless capture (lavapipe, 1280x720) of `hud_title` and `hud_pack` on this branch: both axes show as axes in the
  hotbar and the Pack's bottom row and output slot. Materials (logs, sap, sapling, gem dust, ice, stone, grass) show
  their own icons.
- `cargo test -p terrane_app --lib`: 150 pass. `cargo fmt -p terrane_app -- --check`: clean.

## Not verified
- Tools other than the Oak Axe were not captured individually. The fix covers every item that uses `texture()`, but the
  in-game check is only the axe and materials.
- Not seen on a GPU.

# Menu frame drops: CPU side (11 Dec 2026)

## Made
- `creative::shown` keeps its answer per (tab, search) and returns a shared `Arc<Vec<Listing>>`; the sorted item list is built once. The creative face called `shown` about 20 times a frame (tab ink, tab counts, search count, grid), each time rebuilding and sorting the whole catalog with string work.
- `hud run`, `hud show`, `face book`, `face creative` timers under `TERRANE_AB_UI_TIMING=1`.
- Audit: docs/audits/AUDIT_MENU_CPU_2026-12-11.md.
- Test: the kept list equals a fresh filter for several tabs and searches.

## Verified (and how)
- Headless (Xvfb + lavapipe, seed 7, view distance 2, 4-core cloud box), mean over 300 frames, `TERRANE_AB_UI_TIMING=1`:
  creative face 3.67 ms -> 0.55 ms; HUD egui run with the Pack open 5.30 ms -> 2.38 ms. Closed HUD run 1.5 ms (unchanged). UI paint 0.1-0.2 ms.
- `cargo test --release -p orvale_core creative` (18), `orvale_game` tests pass.

## Not verified
- Frame rate on a real GPU. The 9-17 fps cliff (60-110 ms a frame) is far bigger than 5 ms of layout, so the world pass plus glass blur is still the likely main cost; needs the PC frame log (VERIFY_PLAN section 7 step 4) and the frozen backdrop toggle.
- Captures not re-compared: the list is identical by test, so pictures should not change.
- Ir per frame not taken (callgrind under lavapipe is not usable); ms are wall time on a noisy box.

## Next
- PC frame log with the creative menu open, then `TERRANE_MENU_BACKDROP` if world and glass dominate.
- Hearthbook face not profiled yet (`face book` timer is in).

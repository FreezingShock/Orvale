# Session: write the identity draw order once (4 Dec 2026)

Thread: "Audit code after today's merges", follow-up on Finding 2 of `docs/audits/AUDIT_2026-12-merges.md`. Coordinator asked for the fix with lavapipe captures and a before/after CPU timing.

## Made

- `crates/terrane_app/src/pool.rs`: `Pool::write_order` does its per-frame distance work and order upload only when `TERRANE_SORT_OPAQUE` is on. With sorting off the record order is the identity, which `Page::new` now writes once at creation (`create_buffer_init`), so unsorted frames write nothing.
- `identity_order()`: the identity is `0..PAGE_SLOTS` twice, one run per kind, not one run of `0..2*PAGE_SLOTS`.
- Unit test `identity_order_is_what_an_unsorted_frame_would_write` in `pool.rs`: for several used counts, the unsorted `draw_rank` output for both kinds equals `identity_order()`.
- Page draw order (`page_order`) is still set every frame, so the draw sequence is unchanged.

## Verified

- `cargo test --release -p terrane_app --lib pool::`: 6 pass, including the new test.
- Lavapipe captures (Xvfb, Mesa lavapipe ICD), baseline build of `origin/main` against this build, same command `preset:spawn,far_view,plants_meadow`, seed 7: `spawn.png` and `far_view.png` are byte-identical (same md5).
- `plants_meadow.png` is not deterministic. Two baseline runs of the same command differ by 62 pixels (max channel diff 9). Two new runs differ by 127 pixels (max 50). Base against new falls in the same range, so this is streaming timing, not this change. This preset is not a regression check.
- CPU time in `write_order` (temporary instrumentation in both trees, not committed; first 200 calls of `preset:spawn`, `TERRANE_CAPTURE_HOLD=20`, `TERRANE_CAPTURE_NOIMAGE=1`, lavapipe): baseline 80.1 and 68.9 us per call, new 0.68 and 0.68 us per call.

## Not verified

- No real GPU here: lavapipe is software Vulkan. A PC capture check is still needed before calling it checked on hardware.
- Frame-level CPU effect in the game was not measured, only the `write_order` call.
- Windows and macOS builds: CI runs them.

## Next

- PC: after merge, run `preset:spawn,far_view` on `main` and compare with the PC's earlier captures.
- Findings 1 and 6 of `docs/audits/AUDIT_2026-12-merges.md` wait for #76 and #290.

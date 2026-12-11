# Session: audit and refactor of the 7 Dec merges

## Made
- `docs/audits/AUDIT_2026-12-07-merges.md`: audit of #496 to #533, with owners for each open item.
- `crates/terrane_app/src/hud/mod.rs`: `smooth01` replaced by `terrane_core::noise::smoothstep`; `ease_out_back`
  and `ease_out_cubic` replaced by `terrane_ui::motion::out_back` and `out_cubic`. Local copies removed.
- `crates/terrane_app/src/render/ring.rs`: local `ease_out_cubic` replaced by `terrane_ui::motion::out_cubic`.

## Verified
- `cargo check -p terrane_core -p orvale_core`: no warnings.
- `cargo check -p terrane_app --no-default-features`: passes; 3 pre-existing warnings in files not edited here.
- `cargo test --release -p terrane_core`: 324 passed, 0 failed (includes the boundary guard).
- `cargo test -p terrane_app --no-default-features`: 223 passed, 4 ignored.
- All repo paths named in INDEX, MODULE_MAP and PITFALLS exist.

## Not verified
- Clippy not run. Windows and Mac builds not run here; CI covers them.
- Visual output of the HUD pop, lift and scatter animations not seen. The swap keeps the same formulas, checked by reading.
- Colour-mix duplicates (10 copies) not changed: some round and some truncate, so a merge changes pixels.

## Next
- Menu, map and launcher owners take the colour-mix proposal (audit section 3b).
- Move `out_cubic` into `terrane_core::anim` so `toast.rs` can use it.
- Split `hud/mod.rs` (2402 lines) with the HUD owner.
- Check the date on `docs/audits/AUDIT_2026-12-08-overnight.md`.

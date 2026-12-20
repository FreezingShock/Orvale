# Shared roof helper (20 Dec 2026)

## Made
- `garden_layout/roof.rs`: `inverted` (opposite-facing `_top` twin, all 44 `STAIR_BASES`) and `with_undersides`. Barns now use it; the Growers' homestead used a same-facing copy (the wrong way) and now uses the shared one, so its ceiling changes.
- BUILDING.md points at roof.rs.

## Verified
- `cargo test --release -p orvale_core garden_layout`: 41 pass.

## Not verified
- Homestead underside not captured after the facing change; not on a GPU.

## Next
- Capture the homestead interior looking up.

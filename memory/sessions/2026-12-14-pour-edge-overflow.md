# 2026-12-14 Poured-water edge read

## Made
- `mesh::poured_cell`: a neighbour outside the padded chunk (`P`) now counts as "not spilling". Before, a poured cell on the pad edge gave index -1 as usize: a panic in debug (the two `tests/shared.rs` tests), and in release a wrapped index that read some other cell silently.

## Verified
- `cargo test -p terrane_core` passes in debug, including the two failing tests.

## Not verified
- Release output near poured water on chunk edges may change (it was reading a wrong cell); no capture, no GPU.

## Next
- Look at a bucket-poured pool on a chunk edge on a GPU run.

# 2026-11-30: cut the cost of coarse water near the sea line (thread `claude/water-ring-lines`, PR #50)

## Made
- Level-1 columns now take the exact four fine heights only when their 3x3 centre window is within 12
  blocks of `SEA` (47). Further away, the window minimum is their lowest ground, with no extra height calls.
- Inside that band the centre sample is reused as the fine column at (1, 1), so three height calls per cell
  instead of four. `gen.rs` `columns()`.
- Merged as 6580940 (squash). Follows #24, which made coarse water use the exact low ground.

## Verified
- `cargo fmt --check`, `cargo test --release -p terrane_core` (all pass, including
  `coarse_cells_are_water_wherever_fine_water_is`). Clippy is clean on this change.
- Bench, seed 7, same machine, two runs each: before #24 (1985474) 1.42 s and 1.49 s; main with #24
  1.69 s and 1.77 s; #50 1.58 s and 1.53 s. Quads identical (835,284).
- CI on 5ce276d: core-tests, app-windows, app-macos and lint all green.

## Not verified
- Not seen running. The coordinator's far_view capture on main (with #24) shows no holes at the ring edges.
- The cost is only about half recovered. The rest is the exact samples inside the 12-block band. Cutting
  more needs a different way to get the low ground, not a wider or narrower band.

## Handed off
- The dithered crossfade for ring boundaries belongs to the "Smooth LOD pop-in and pop-out" thread. It needs
  `lod::select`, the world worker and `shader.wgsl` together, after the `main.rs` split. Not started here.

## Known, pre-existing
- `plan.rs:136` has a `map_or` clippy lint that fails `-D warnings` on main. Not touched here.

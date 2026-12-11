# 2026-12-07 coarse water depth

## Made
- `seabed::water_depths`: on coarse levels (1 and up) the inside corners take the mean depth of the four generated
  columns round them; the border corners are still sampled exactly, so chunks and LOD rings meet without a colour
  seam. `TERRANE_EXACT_WATER_DEPTH=1` restores exact sampling everywhere (output byte-identical to before).
- `tests/water_depth.rs`: border corners equal an exact sample; inside corners average under 1 block off.

## Verified (and how)
- Instruction count (callgrind, seed-7 3056-chunk view, one thread, generation plus water depths for the 535 coarse
  chunks holding water): exact 38.25G, new 33.43G (-12.6%). Depth time alone 491 ms to 88 ms (wall, noisy box).
- Depth difference over all 174,754 wet corners: 71% identical, 96% within 1 block; 9% flip between 0 and 1-ish on
  shore lines. The water shader uses depth through smooth curves (colour fade, wave damping), so this reads as a
  slightly softer shoreline tint at a distance.
- `cargo test --release -p terrane_core` passes.

## Not verified
- Not seen on a GPU. Level 0 is unchanged.

## Next
- None needed. If a shore tint looks off at distance, flip the toggle to compare.

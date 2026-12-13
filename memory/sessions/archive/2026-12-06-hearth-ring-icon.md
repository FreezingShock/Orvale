# 6 Dec 2026: Hearth Level ring, label removed and campfire redrawn

## Made
- Hearth Level ring tile: no label under the ring (its name is in the tooltip). Ring back to a larger size (centre radius 36 px,
  9 px from the top, centred in the 96 px tile). Inside: the campfire icon and the level number. The "XP/100" line is gone from
  the ring; XP is in the tooltip.
- `level` sprite in `crates/orvale_core/src/hub/sprites.rs` redrawn: a taller flame over crossed logs on a stone base.

## Verified (how)
- `cargo test --release -p orvale_core -p orvale_game`: pass (Linux container).
- `cargo fmt --all -- --check`: clean.
- Headless capture `hub` at 1280x800 (software Vulkan), cropped the ring area and read it. Label gone, ring clear of the tile
  edges, campfire reads as a fire with logs at this size.

## Not verified
- How the new campfire reads on the PC GPU, and the ease-in on open. Captures have no open time, so the ring is drawn full.

## Next
- Nathan's PC check. If the flame still reads as a bulb, redraw the `level` sprite at a larger ring size.

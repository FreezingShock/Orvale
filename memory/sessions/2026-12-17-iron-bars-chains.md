# 2026-12-17 Iron bars overhaul, Blockbench chain and lanterns

## Made
- `orvale_core/src/iron_bars.rs`: iron bars grate from Nate's multipart JSON (post, side rods, inner links high/low by cell
  hash, crossing links at rows 7-8), joins bars and solid cubes, collision via an undrawn shape rule, item model (three rods).
- `terrane_core::block::mark_undrawn_shape` + mesher skip (generic).
- `chains.rs` rebuilt from Nate's `chain.json`, turned 45 degrees by the prop layer; lying chains centred in the cell; hook
  piece carries a hanging lantern or chain into a lying chain above. Chain item shows three links, a step lighter.
- Lanterns: 7-row body and 2-row cap (Nate's JSON); standing lantern gets a turned plus knob, hanging lantern a turned chain
  to the ceiling; wall lantern keeps its handle loop. Lantern item shows the knob.
- `container_lab`: iron bars yard (run, L, T, wall run, lone rod) and close chain views.

## Verified (and how)
- `cargo test --release -p orvale_core` (all pass), `cargo test --release -p terrane_core` (all pass, boundary guard included).
- Headless Xvfb + lavapipe captures of `container_lab` and `hand_hold_iron_bars_block`, `_chain`, `_lantern`; icon audit sheet.
  Shots in /mnt/project-files/iron-bars-chains/.

## Not verified
- Real GPU look; placing and breaking by hand; collision walking into bars; shading of turned faces on a real GPU.

## Next
- Nate's verdict on the bars' random mix and colour; PC GPU check of `container_lab`.
- Character hall thread swaps the hall's rods for chains (not touched here).

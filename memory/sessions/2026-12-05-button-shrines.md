# Button shrines (button hub v2, part 1 of 3)

Plan: `docs/plans/button-hub-v2.md`.

## Made
- Each button is one shrine: 3 x 3 dais (the plate) at `dz` 2..=4, back posts and lintel in the skill's frame
  colour, an arm with a glowing sigil, model (scale 1.2, was 1.6) floating over the dais at y 3.05.
- Plinth blocks removed (`layout::block` and its village call are gone); walkway row at `dz` 5.
- Rim light fills with skill level progress, pulses at 4 Hz while stood on, flashes on press, dims on refusal.
- Models sway about 12 degrees and ease round to face a player within 6 blocks; refused presses shake.
- Deviation from the plan: the dais is 0.14 tall, visual only, so feet stay on the paving (no collision change).

## Verified
- `cargo test -p orvale --lib buttons`: 33 pass, incl. head clearance, lowest lift, rim fill, refused shake.
- Headless captures `button_line` and `button_close` (Linux, software GL): each button reads as one object.

## Not verified
- Real GPU look. World digests change again (the pad's plate rows moved); new baselines not recorded.

## Next
- Part 2: tooltips (`buttons/sidebar.rs` data). Part 3: left stats sidebar below the F3 panel.

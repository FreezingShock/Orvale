# Session: rustic pass for the Orvale look

## Made
- `crates/orvale/src/theme.rs`: detailed 16 by 16 cairn, chamfer and step sizes, slider sizes, panel frame and ornament sizes, spacing scale, motion durations. Three new tests (grid bounds, control sizes, motion timing).
- `docs/game/ORVALE_LOOK.md`: two-tier mark rule and the rustic pass spec.
- `brand/orvale-look-rustic.png`: board of the new pieces, generated from the same geometry as `theme.rs`.

## Verified
- `cargo test --release -p orvale theme`: 6 pass.
- `cargo fmt -p orvale -- --check`: clean.
- Board rendered in headless Chromium at 2x and checked by eye.

## Not verified
- Not seen in the game. The controls and animation are not built yet (UI thread).
- The mark is blocks with chipped edges, not hand-drawn. Whether it reads as "rustic" enough is for Nate to judge on the PC.

## Next
- UI thread builds the controls and animation from the spec.
- Capture the title screen with the detailed mark on the PC.

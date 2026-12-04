# Breaking system (2026-12-03)

## Made
- `orvale::breaking`: hardness per block, unbreakable list, break time per mode and break power, crack stage.
- Hold-to-break in Survival, instant break in Creative on the press, nothing in Adventure.
- Crack lines on all six faces of the aimed block, ten stages, drawn as a dark line list.
- Worker sends the aimed block's id with the target, and refuses to break unbreakable blocks.
- Edit tests now use stone for break and remesh checks. Marble is unbreakable, so those tests moved off it.

## Verified
- `cargo test --release --workspace` passes, including orvale breaking tests (5) and a worker test for marble.
- `cargo fmt --all -- --check` clean.
- Headless capture `crack_2`, `crack_5`, `crack_8`: the cracks grow from a few branches to the full set.

## Not verified
- Holding the button in a live window. The timing, the hold release and the one-break-per-press rule are read from code.
- Cracks on the other faces: the capture only shows the top face.
- Lines are 1 pixel, so they are faint at distance.

## Next
- Tools: tiers and break power from gear.
- Landmark protection beyond marble, if Nathan wants more.

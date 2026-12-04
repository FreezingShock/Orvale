# 2026-12-04: dark slivers in underwater_shafts (investigation and capture toggle)

Thread: "Advance the rendering roadmap". Branch `claude/project-thread-jv4gna`, from main at 0b9ad2f (after #167).

## Asked
Nathan approved fixing the render bugs. The PC reported dark slivers in the top half of the `underwater_shafts`
capture, still there after #149. Find the cause, and add a `TERRANE_SHAFTS` toggle so the PC can compare two
captures on the same commit (there is no pre-#146 baseline).

## Changed
- `terrane_app/src/water.rs`: `Renderer` has `shafts_on`, read from `TERRANE_SHAFTS` in `new()`. `off` or `0`
  turns the shafts off; anything else, or unset, leaves them on. The shaft draw is gated on it.
- `docs/REFERENCE.md`: `TERRANE_SHAFTS` row in the environment table.
- No change to rendering output with the variable unset.

## Found (headless capture, lavapipe, preset `underwater_shafts`)
The slivers reproduce headless. Each experiment below was a temporary edit, then reverted. None is in this PR.
- Removing the light shafts: slivers stay. Shafts are not the cause.
- Removing the water surface: slivers stay.
- Removing the props and the leaves, and removing the ground plants: slivers stay.
- Removing the sky pass: slivers stay.
- Skipping the opaque solid-world pass (`OPAQUE`): slivers gone. This is the only experiment that removed them.
- A haze above `SEA_F` in `shade()` (`shader.wgsl`) did not remove them. Reverted.

Conclusion so far: the slivers come from the opaque solid-world geometry. The view is at y≈44.5, below sea level
(47), so the geometry is probably underwater terrain. Culling is off, so back faces (undersides seen from below)
are drawn, and they get only ambient light, which reads as dark.

## Not verified
- The root cause is not confirmed. "Back faces of underwater terrain" is a hypothesis, not a finding.
- No fix is in this PR. The next check is to turn culling on for the solid pass underwater, or to probe the blocks
  near (300–320, 44–48, 100–120) in `terrane_core`, and see which faces are drawn.
- Not seen on the PC yet. Nathan's PC should run `underwater_shafts` with `TERRANE_SHAFTS=off` and with the default
  on this commit, and compare.

## Verified
- `cargo fmt --all -- --check`: clean.
- `cargo test --release -p terrane_app`: 76 passed, 2 ignored.

## Next
- Confirm the cause (culling test or block probe), then fix in the solid-world pass.
- PC capture pair with `TERRANE_SHAFTS=off` and on.

# 2026-12-09: screen-space god rays

Thread: "Replace light ray props with screen godrays". Branch `claude/project-thread-lb5ihh`, from `origin/main` at `da7da8b`.

## Made
- Removed the underwater light-shaft props (`water.rs`, `water.wgsl`) and the sky's cloud-edge `sun_shafts` (`atmosphere.wgsl`).
- Added `godrays.rs` and `godrays.wgsl`: one additive fullscreen pass, depth-masked toward the sun, streaks underwater.
- `render/mod.rs`: the depth buffer gets `TEXTURE_BINDING`; the pass is rebuilt on resize. `render/draw.rs`: the pass runs
  after the water. `TERRANE_GODRAYS` = off / low / high.
- Capture preset `underwater_shafts` renamed `underwater_godrays`; `forest_edge_wide` also serves as `godrays_forest`.
- Docs: REFERENCE, kb rendering and tooling pages, APP_STRUCTURE, RENDERING_ROADMAP U2 row, GAME.md.
- Decision: `memory/decisions/2026/2026-12-09-screen-godrays.md`.

## Verified (and how)
- `cargo build --release -p orvale_game`: passes.
- `cargo test --release -p terrane_app`: 263 passed, including the new naga parse and validate test for `godrays.wgsl`
  and the `TERRANE_GODRAYS` mapping test.
- Headless lavapipe captures (Xvfb, `preset:`): `sky_rays` on and off, `forest_edge_wide+sky_golden`, `underwater_godrays`
  on and off. Rays visible in the sunset sky and through the forest canopy. Underwater streaks visible, subtle.
  Captures are in `/mnt/project-files/godrays/`.
- The white ground at the bottom of the underwater capture is there with rays off too, so the pass does not cause it.

## Not verified
- Not seen on a real GPU. Lavapipe is software Vulkan, so the timing means nothing.
- No frame-time bench yet. The GPU timer has no slot for the pass, so the PC run compares whole-frame times.
- Clouds do not block the rays (see the decision). Underwater is a streak approximation, not real caustics.
- Only the sun's own direction is used; the moon has no rays.

## Follow-up (same thread)
- Cloud cover per sky sample in the march, so clouds break the shafts (`cloud_cover`, `pixel_dir`, `inv_vp` in the uniform).
- Underwater: animated caustic bands along the sun's screen direction instead of radial streaks.
- Lavapipe captures: `sunset_clouds_on.png` and `underwater_caustics_on.png` in /mnt/project-files/godrays/. The underwater bands are faint on the preset; the PC look decides their strength.
- Cost of the per-sample cloud test is not measured. It adds two slab evaluations per sky sample, so the PC bench must compare off/low/high.

## Next
- PC bench before and after (main vs this branch, `TERRANE_GODRAYS=off|low|high`), one job at a time through the coordinator queue.
- Give the pass a GPU timer slot if the bench needs it per pass.
- Cloud coverage into the pass, so clouds cast shafts again.

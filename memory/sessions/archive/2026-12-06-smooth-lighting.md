# Session 2026-12-06: smooth lighting

## Made
- Shader: occlusion strengthened and applied to the sun term at half strength (`shader.wgsl`, `fs_main`).
- `smooth_lighting` setting (orvale_core `Settings`, default on), a Graphics toggle in options, env `TERRANE_AO=off`.
- Decision: memory/decisions/2026/2026-12-06-smooth-lighting-strength.md.

## Verified (and how)
- `cargo test --release -p orvale_core`: 349 passed. `cargo build --release -p orvale_game`: ok.
- Headless capture on Xvfb with lavapipe (software renderer), seed 7, presets plaza, stand_plaza, night_village, before and after. Before and after PNGs are in /mnt/project-files/smooth-lighting/.

## Not verified
- Mesh time and memory: unchanged by this PR (mesher untouched), so not benched.
- Real GPU look (PC or Mac) and night shots with the new shade.
- Windows and Mac builds: CI.

## Next
- Nate's sky quality bar: sky-tinted ambient and bounce light, subtle per-face colour variation, sun-tinted edges at dusk (no textures).

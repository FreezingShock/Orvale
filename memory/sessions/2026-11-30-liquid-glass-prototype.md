# Session: liquid glass menu prototype

## Made
- `crates/terrane_ui/src/glass.rs` and `glass.wgsl` (engine, no game names): a dual-filter blur (1/2, 1/4, 1/8 and back up) of a copy of the finished frame, then rounded panels that sample the blur bent inward at the rim, with a little colour split at the edge, a tint, a rim line and a moving sheen. Panels are premultiplied alpha, drawn in the order given. Capacity 128 panels per frame.
- `crates/terrane_ui/Cargo.toml`: adds `bytemuck` (derive), already in the lock for terrane_app.
- `crates/terrane_app/src/menu/liquid.rs` (game look): the tints, corner radii and refraction depths of the glass, and the helpers the menu calls where it would paint a stone fill. Stone stays the default.
- Glass branches in `menu/widgets.rs` (button face, toggle track, slider rail and fill, knob, selected tab), `menu/pause.rs` (backdrop, panel sheet with a reserved draw slot, seed field), `menu/title.rs` (sunset becomes a scrim tint), `menu/options.rs` (scrim and one sheet behind the settings).
- `menu/mod.rs`: `Menu::glass` and `Menu::panels`; `preset_page` now returns a `Preset` and reads `+glass` and screen names after a `+`.
- `main.rs`: the surface is copied (`COPY_SRC`) whenever it allows it, `Gpu` owns a `Glass`, `draw` takes the frame's panels and draws the glass after the world and before egui. `TERRANE_MENU_THEME=glass` turns glass on for a run. Without copy support the glass menus fall back to stone.
- `capture.rs`: a preset name is a pose, then optional `+` parts, e.g. `far_view+pause+glass`. Accepts `pause` as an alias of `pause_menu`.

## Verified
- `cargo build --release -p terrane_app`: builds (one pre-existing warning in `orvale/src/sprites.rs`, not touched).
- `cargo test --release -p terrane_core`: 72 pass. `cargo test --release -p orvale -p terrane_ui -p terrane_app`: pass.
- `cargo fmt --all -- --check`: clean. `cargo tree -i wgpu`: wgpu 24.0.5 only.
- Headless capture under `xvfb-run` with Mesa's software Vulkan (lavapipe), seed 7. Glass and stone checked by eye as PNGs: far_view (sky), spawn (village), ring_water (water), title, options (graphics and controls), seed. Side-by-side image: `/tmp/claude/cap_glass/side_by_side.png` in the session's scratch folder (not committed).
- Fixed in review: the pause sheet was drawn after its buttons, so it washed them out. Its draw slot is now reserved before the content.

## Not verified
- GPU cost. The renderer here is software (lavapipe), so timings mean nothing. Needs a frame-time run on the PC with `+glass` and stone presets side by side. Estimate only: one full-frame copy, then the blur passes at 1/2 size and below, then one panel pass.
- Not seen on Windows DX12 or on macOS Metal. Only the Linux software path was run.
- The HUD, journal and critter UI do not exist in the game yet, so glass covers the menus only.
- Gallery page (`gallery`, `gallery_sliders`) is still stone.
- Legibility is checked by eye on three scenes. Contrast on bright snow or sand is not measured.

## Next
- PC: capture `+glass` and stone pairs over sky, forest and water, and time both with the frame-time readout.
- Decide the default with Nathan (stone or glass), and whether the switch becomes a setting in Options.
- Convert the gallery page and the title's sun, if the glass title should keep the sun.

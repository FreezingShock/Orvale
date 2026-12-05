# In-game text and UI: egui 0.31 over the wgpu frame

Status: Decided

## Decisions
- In-game text, buttons and fields are drawn with egui 0.31.1 (egui-winit 0.31.1, egui-wgpu 0.31.1), in the new engine crate `crates/terrane_ui`. The crate holds no game text or names. It wraps egui, the winit input and the wgpu render pass. The app builds its own windows (`crates/terrane_app/src/menu.rs` for the pause menu) (Decided)
- Versions checked on the crates.io index: egui-wgpu 0.31.1 depends on `wgpu ^24.0.0` and egui-winit 0.31.1 on `winit ^0.30.7`. The egui 0.37 used by the launcher depends on wgpu 30, so the game cannot use it while pinned to wgpu 24. `cargo tree -p terrane_app -i wgpu` shows wgpu 24.0.5 only (Decided)
- The UI runs after the world, in its own render pass that loads the frame and has no depth buffer. It is drawn before the capture copy, so screenshots show the menu (Decided)
- Fonts are the bundled Marcellus (display: titles, buttons) and Spectral Regular and SemiBold (body), from `orvale::theme`. Colours are the Orvale look tokens in `orvale::theme` (Decided)
- The wordless stopgap (rectangles and window-title labels) is dropped. The pause menu has real labels (Decided)

## Why not the others
- egui 0.37 (the launcher's): needs wgpu 30. Upgrading the game to wgpu 30 is its own task and is not done here (Decided)
- A glyph atlas of our own: more code to write without a compiler to check it. Revisit only if egui's cost (build time, binary size) becomes a problem (Decided)

## Open
- The launcher is still on egui 0.37 with the glow backend. To share one set of widgets, move the launcher to egui 0.31 (glow or wgpu) in its own PR. Until then the look is shared through `orvale::theme` and `apply_look` / `draw_cairn` exist in two places (launcher and `menu.rs`). Move them into `terrane_ui` (or a look module) when both use 0.31
- Whether egui's font and text rendering looks right on the PC is not seen yet (no GPU in the cloud). Needs a PC capture of the `pause_menu` preset

**Why:** Nathan wants the launcher, title screen and in-game UI to share widgets and theme, and the game must stay on the wgpu 24 pin.
**How to apply:** new in-game UI goes in `terrane_app` (or a later game crate) as egui code, called through `terrane_ui::Ui::run`. Do not add a second text system. Engine UI code stays free of game names.

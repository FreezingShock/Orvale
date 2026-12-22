# Launch: the UI painter compiles beside the pipelines again

## Made
- #1907 moved `terrane_ui::Ui::new` to the main thread (egui_winit's state is not `Send` on macOS), which also moved
  its painter's compile after the pipelines. `Ui::renderer` + `Ui::with_renderer` split it: the painter is built on
  the screen-pass thread, the input state on the main thread.

## Verified
- `cargo check --target aarch64-apple-darwin --no-default-features -p terrane_app`, `cargo test --release -p terrane_app`.
- Cloud box, software Vulkan: the title screen draws with the menu (scripted shot), no panic.

## Not verified
- A real Mac. The PC time of the painter on its own.

## Lessons
- none: #1907 already added the Mac type-check lesson to `docs/pitfalls/build-and-run.md`.

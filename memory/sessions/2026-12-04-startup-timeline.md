# Startup timeline and parallel GPU setup (4 Dec 2026)

## Made
- `startup.rs`: a launch timeline. Steps mark the time since process start; the app writes one `startup` line to the
  frame log (TERRANE_FRAME_LOG) after the first frame and again when the window first settles. The line names the
  graphics backend and every step: seed, settings, world_thread, plan, audio, app_built, window, adapter, device,
  shader, shadow_pipe, library, the pipelines (world, leaf, sky, snow, outline, crack), props, sea_props, water,
  actors, ui, first_frame, settled.
- `render/setup.rs`: the sprite library is meshed on its own thread from the top of `Gpu::new`, and every pipeline
  and layer after the shadow pipeline is built on scoped threads (`std::thread::scope`), then joined before use.
  The two prop layers now share one library instead of each building their own.
- Nothing about the scene changes. Same descriptors, same order of use.

## Verified (and how)
- `cargo fmt --all -- --check`, `cargo test --release -p terrane_core` (152 unit tests, boundary guard),
  `cargo test --release -p terrane_app` (124 pass, 3 ignored), `cargo build --release -p orvale_game -p orvale_launcher --locked`.
- Capture pixels: `TERRANE_CAPTURE=preset:spawn,plants_forest` with the base commit and this branch, both under
  xvfb with Mesa lavapipe (software Vulkan). ImageMagick `compare -metric AE` gave 0 differing pixels for both.
- Launch timeline on the sandbox (4 cores, Linux, lavapipe, Xvfb). Five runs of the new build: GPU setup done at
  302 to 329 ms, first frame at 564 to 613 ms. The same steps measured with the old serial order: 495 to 515 ms and
  764 to 772 ms. Software Vulkan is not the PC's GPU, so these are relative only.

## Not verified
- Real launch numbers on Nate's PC (RTX 3060 Ti, Vulkan) and Mac (Metal). The 2.4 s title figure was not reproduced:
  the sandbox has no GPU, and its frames cost about 200 ms each, so title streaming is not comparable.
- Windows and macOS builds. CI checks both; nothing was compiled there.
- The game was not seen running on a real GPU. Its look is unchanged only as far as lavapipe captures show.
- Audio open time on Windows and Mac (the sandbox has no sound device: 2.8 ms, failing fast).

## Not done, and why
- wgpu pipeline cache: wgpu 24 supports it on Vulkan only (`Features::PIPELINE_CACHE`, unimplemented on DX12 and Metal).
  The Mac would gain nothing, and NVIDIA's driver already keeps its own shader cache, so the PC gain is unknown.
  The cache needs an `unsafe` disk path and a `cache` argument on about eight pipelines across three crates. Build it
  after the PC timeline shows pipeline creation as the bulk of the launch.

## Next
- Nate runs the game once on the PC and once on the Mac with `TERRANE_FRAME_LOG=frames.log`, then sends the `startup`
  line from each. The backend tag shows whether the PC runs Vulkan or DX12.
- If the sky pipeline (`sky_pipe` in the line) stays the slowest step on the PC, look at its fragment shader first.
- Pipeline cache (Vulkan only) if the PC's pipeline steps are a large share of the launch.

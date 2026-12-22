# Launch: what the pipeline compiles cost, and a cache probe

## Made
- `TERRANE_PIPE_CACHE=<file>` (off when unset): loads and saves a Vulkan pipeline cache for the world, leaf, sky,
  weather, water, actor and line pipelines.

## Verified
- wgpu 30.0.2: only the Vulkan backend has a pipeline cache; the DX12 and Metal ones are empty stubs, so a Mac gets
  nothing from it.
- Naga on the 4-core cloud box: parse 20 ms, validate 3 ms, SPIR-V 2 to 3 ms per entry point of the world shader. So
  the seconds in the sky, actor and world pipelines are the driver's compile, not wgpu's translation.
- The title draws the world, leaves, sky, water, props and villagers, so none of the slow pipelines can wait behind
  its first frame.
- The splash's 1.8 s minimum counts from app start (`app/mod.rs`, `App::started`), so on the PC it has already passed
  at the first frame; only the 0.6 s fade is added.
- Cloud box: the game runs with the cache off, cold and warm. Software Vulkan saves a 96 byte header, so it times
  nothing. `cargo test --release -p terrane_app`.

## Not verified
- Whether NVIDIA's own disk cache already covers this: only a PC A/B tells.

## Next
- PC: `title_play_launch.input`, alternating: unset, then a file deleted before the run (cold), then the same file
  again (warm). Read `menu_frame`, `sky_pipe`, `actors`, `world_pipe`.
- If it does not help: show the splash as soon as the UI painter exists and compile behind it (the window stays hidden
  until the first frame today, about 3.7 s on the PC).

## Lessons
- none: findings are here.

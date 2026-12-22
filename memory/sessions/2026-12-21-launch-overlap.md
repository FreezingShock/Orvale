# Launch: overlap the graphics setup

## Made
- The wgpu instance is created on a thread as soon as the settings' environment is set, not inside `Gpu::new`.
- God rays, post, half sky, cloud cache, culler, the two egui painters, glass and the reveal ring are built on one more
  thread beside the main pipeline compiles, not after them.
- `TERRANE_PIPE_OVERLAP=0` restores the old order. New startup marks: `instance`, `screen_passes`.

## Verified
- Cloud box, 4 cores, software Vulkan, seed 7, two runs a side: `menu_frame` 3738 and 4224 ms off, 3534 and 3080 ms on.
  `screen_passes` took 600 to 700 ms after `pipelines` when off, and ends before `pipelines` when on.
- `tools/snap.sh`, two views: the same picture on and off (1 pixel differs; one view varies run to run by itself).
- `cargo test --release -p terrane_app`.

## Not verified
- The PC and Mac. A real driver may serialize the compiles, which would hide less of the screen-pass time.

## Next
- PC: `title_play_launch.input` three times a side, read `menu_frame` in the `load ... startup` line.
- The window is hidden until the first frame, and the splash holds at least 1.8 s plus a 0.6 s fade before the title
  (`app/splash.rs`). Shortening the hold, or showing the splash before the world pipelines exist, changes what the
  player sees: Nathan's call.

## Lessons
- none: the finding is in this log and the audit of the same day already named startup pipeline order.

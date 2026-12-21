# Launch to world: audit and first cuts (21 Dec 2026)

## Made
- Audited title, Play, world list, New World, `open_world` and the first view by reading the code and running the
  scripted flow headless (`TERRANE_PLAY_WORLDS=1`, private saves, `TERRANE_CHUNK_LOG`).
- New World form: a blank Seed now stands for a seed picked when the form opens (`State::pending`), so the world can be
  prepared before Create. Once the Seed field has rested 350 ms, its plan is built on the prefetch thread
  (`terrane_app::seed::prefetch_plans`). `TERRANE_WARM_NEW=off` turns it off.
- World list: hovering a row asks for that world's plan (the three most recent were already asked for when the menu opens).
- `open_world` skips the blocking save while the open world is only the title's backdrop (`App::resumed` false). Once a
  world has been played the save stays synchronous. `TERRANE_OPEN_SAVE=sync` restores the old behaviour.
- `open_world: plan wait` line in the chunk log, so the plan cost on the opening frame is visible.

## Verified (and how)
- Cloud box, 4 cores, software Vulkan, blank-seed Create (frame-thread wait for the plan): 219.8 ms off, 0.0 ms on.
- Opening a listed world from the title: `switch: save` 20.7 ms before, 0.1 ms after.
- `cargo test --release -p orvale_game worlds` (2 new tests), `cargo fmt --check`.

## Not verified
- Anything on a real GPU, Windows or Mac. The cloud box cannot time pipelines, the first present or the splash.
  Startup marks on the cloud box (lavapipe): settings 177 ms (mostly the main-thread `WorldPlan`), pipelines 2.9 s,
  `ui` step 630 ms, first frame 15 s (software present).
- No look change was intended; no captures compared.

## Findings, not done
- Startup builds the plan (about 170 ms) on the main thread before the window exists. Overlapping it with window and GPU
  creation needs `run` split so the App is built after the window; not attempted without a GPU to bench.
- Pipeline creation (snow, leaf, sky, world, actors) runs one after another in `render/setup.rs`; wgpu allows creating
  them on several threads. Candidate for a PC bench behind a toggle.
- `Map::reset` costs about 19 ms on the opening frame (rebuilds the whole map, drops the old thread).
- Opening a listed world always restarts the world thread, even when its seed equals the title backdrop's. Safe reuse
  needs the backdrop to use the listed world's save folder, so the backdrop would have to open the last listed world.

## Next
- PC run: `startup` line with TERRANE_FRAME_LOG, and Play to first settled frame, before and after this PR.

# 2026-12-13 Audit game load and launcher update speed

## Made
- `app::run` builds the world plan once (`WorldPlan::with_spawn`) and shares the `Arc` with the world thread and the
  app. Before, a launch built it three times: `WorldPlan::new` on the main thread, `with_spawn` on the world thread,
  and `with_spawn` again on the main thread for `App::terrain`. Same plan content, so the world is unchanged.

## Verified (and how)
- Cloud box, 4 cores, lavapipe, Xvfb, `TERRANE_FRAME_LOG` startup line, preset `spawn`, seed 7, two runs each:
  - before: `app_built` 272/267 ms, `window` 282/276 ms, `first_frame` 1968/1930 ms.
  - after: `app_built` 154/159 ms, `window` 165/169 ms, `first_frame` 1775/1797 ms. Window opens ~115 ms sooner.
- `WorldPlan::new` alone (release): 140 ms seed 7, 208 ms seed 2026, 159 ms seed 1, 115 ms seed 5015. Callgrind:
  96% in `rivernet::acc` via `plan::route_on_land` -> `terrain::base_parts`. Left to the rivers thread (owns
  rivernet.rs / plan.rs); they were told.
- Launcher rebuild (`cargo build --release -p orvale_game`, incremental, 4 cores, a real one-line change): no change
  0.3 s; orvale_game 0.6 s; terrane_app 7.0 s; orvale_core 3.8 s; terrane_core 4.2 s. Cold release build ~16 min.
- Load log cold vs warm (chunk cache): cold `near_done` 8.0 s / `all_done` 22.4 s, warm 2.3 s / 15.7 s. On lavapipe the
  mesh pool sits in back-pressure idle (`behind`) most of the time: the app's frame rate (~3 fps software) is the
  limit, so these numbers say nothing about the PC.

## Not verified
- Not run on a real GPU yet; PC job (startup line x3, launcher fetch/build timings) asked of the GPU queue.

## Next
- Plan build (rivernet::acc) is the largest pre-window cost left: rivers thread.
- The launcher rebuilds itself whenever `orvale_core` changes (`affects_launcher`), i.e. most merges: a second build
  and a relaunch. Shrinking the launcher's dependency on orvale_core (it needs settings/paths only) would skip that.
- Incremental rebuild ~4-7 s here is near rustc codegen of terrane_app/orvale_core; 10x would need crate splits.

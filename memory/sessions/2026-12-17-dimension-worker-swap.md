# Dimension worker swap (PR 2 of the dimensions plan)

## Made
- `worker::start_world_in(seed, view, leaf, plan, Option<DimensionSpec>)`; `start_world` calls it with `None`.
  A dimension generates from its own seed (plan and gen cache), saves under `<main world folder>/<save_dir>`
  (map tiles too), uses its own `Limit`, gets no character hall zone, and the same chunk budget (spec budget 0 =
  main world's). Logs `dim: start ...` through `pool::log_mark`.

## Finding (changes the plan)
- The app already stages a second world thread while the old one runs (`stage_world` / `finish_switch`, the seed
  switch prefetch). A dimension swap should reuse that: fresh thread and channels, so old meshes can never arrive
  after the swap. No `dim` generation tag and no active/parked map inside one worker are needed.
- Cost: the main world's thread is retired on entry, so "keep chunks near the return portal" becomes "stage the
  main world around the portal while the return conjure plays" (its gen cache makes that warm). Measure on PC.

## Verified
- `cargo check -p terrane_app` clean on Linux. Main-world path unchanged (spec `None`).

## Not verified
- Not run. No caller passes a spec yet, so nothing visible changes. No bench (no hot path touched).

## Next
- PR 3: Thinway walk-in calls a `stage_dimension` twin of `stage_world` during the conjure and `finish_switch`
  on walk-in, test plate as the second world; TERRANE_INPUT round trip; PC timing through the coordinator.

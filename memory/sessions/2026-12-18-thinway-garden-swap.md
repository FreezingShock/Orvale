# Thinway walk-in swaps to the Garden (PR 3 of the dimensions plan)

## Made
- `orvale_core::thinway::dimension(hold)`: Ondra's Garden is dimension 1, fixed seed `GARDEN_SEED`, 320-block
  square, saves in `<world>/dim_garden`, same budget as the main world. Its ground is a test plate (the spawn plaza on
  its seed) until the Garden layout (plan PR 7).
- `app/travel.rs`: conjuring the gateway starts the target world's thread at once (`start_world_in`), so it streams
  for the ~2.5 s of the conjure; walking through swaps on that frame: no screen ring, no reveal, `begin_plain`, the
  gateway's colour wash covers it. Inside a dimension Home opens and every gateway leads home to the spot you left
  from; the main world is staged around that spot during the conjure (the "proximity" keep, Nate 17 Dec).
- A gateway that closes unused drops its staged world. A save inside a dimension keeps the main-world spot as pose.
- Script ops `conjure <slot>` and `expect dimension <id|none>`; script `docs/workflow/input-scripts/thinway_garden.input`.
- `dim: preload` and `dim: swap ... ms, N messages ready` lines in the pool log (`TERRANE_DIM_LOG=1` prints them).

## Verified
- `cargo check -p terrane_app` clean; boundary guard green (travel.rs names no game words; game picks stay in
  character.rs).

## Not verified
- Not run anywhere yet. The script and swap timing go to the PC through the coordinator.
- Known gaps: chests, signs and banners placed in the Garden save into the main world's files (fix with the Garden
  layout PR). No void catch past the Garden's edge yet (PR 7). Map tiles of the Garden save in `dim_garden/map`.
- No load bench: the main-world path does not change unless a gateway to a built Hold is conjured.

## Next
- PC run of thinway_garden.input with TERRANE_DIM_LOG=1; then PR 4 (respawn table wired to the break path).

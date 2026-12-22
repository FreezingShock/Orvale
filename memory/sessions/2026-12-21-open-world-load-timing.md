# Load timing: fix `near_done`, time opening a world

## Made
- `near_done` (load log and the frame log's startup mark) now counts the batch still being meshed. It fired with
  near chunks unsent. `Msg::Pending` is unchanged.
- New `near_in`: the render side has taken every chunk message sent up to `near_done`.
- Opening a listed world prints `load open` and restarts the load log, so the times count from the click.
  A world thread being replaced cannot mark the new load.
- `docs/workflow/input-scripts/open_world_load.input`: title Play, world list, open the seed's world.

## Verified
- Cloud box, 4 cores, software Vulkan, seed 7: the script reaches the character hall; `load open`, then `near_done`,
  `near_in`. `cargo test --release -p terrane_app`.
- PC data from PR 1879's runs: at 8 near threads `near_done` fired with `mesh 0 ms in 0`, so that 170 ms gain was the
  log, not the game. The default thread count stays.

## Not verified
- Times on the PC or Mac. `all_done` did not arrive within the script's wait on the software renderer.

## Next
- PC: run the script three times at defaults and three with `TERRANE_NEAR_THREADS=8`; read `near_in` and `all_done`.
- Startup: first title frame comes about 4.5 s after launch on the PC, mostly pipeline and UI creation
  (`load ... startup` line: `pipelines`, `ui`). Chunk work is done long before.

## Lessons
- `tools/lesson.sh timing`: a mark must count work in flight.

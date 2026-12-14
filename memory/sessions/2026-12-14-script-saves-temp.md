# Scripted and capture runs save to a temp folder (14 Dec 2026)

## Made
- `terrane_app::seed::saves_dir()`: `saves` normally; under `TERRANE_INPUT` or `TERRANE_CAPTURE` a fresh
  `<temp>/terrane_run_<pid>/saves`. Every save path in terrane_app (profile saver, region store, map tiles, sky time,
  home, chat commands, seed memory) goes through it.

## Verified (and how)
- Found while running `cherry_harvest.input`: a run wrote `saves/seed_7` and the next run started with the bush picked.
- After: a scripted run on Linux (lavapipe) left no `./saves`; its world went to `/tmp/terrane_run_<pid>/saves/seed_7`.
- `cargo build --release -p orvale_game` passes.

## Not verified
- Windows/Mac paths (std::env::temp_dir; CI builds both). The PC GPU check no longer touches `saves\` in its checkout.

## Next
- Old temp folders are not cleaned up (one per run, small).

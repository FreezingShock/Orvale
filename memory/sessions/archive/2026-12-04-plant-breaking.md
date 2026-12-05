# Plant breaking and sweep-break on instabreak

## Made
- Held left button sweeps: an `instabreak` block (registry flag, `orvale::mining::is_instabreak`) breaks the moment
  the aim is on it, with no rest. Survival and Creative both. Adventure never.
- Plants are targets: `orvale::ground::plant_at` reads one column (the same rule the mesher uses) and
  `plant_along` samples the ray every 0.05 blocks up to the first block. The aim outline shows the plant's cell.
- Breaking a plant removes it and saves the removal per cell: `Overrides` gets a `PLANT_GONE` entry
  (`terrane_core::edit`, `World::remove_plant`, `Shared::plant_removed`). The mesher skips removed plants and the
  chunk is meshed again. See `memory/decisions/2026/2026-12-04-plant-removal-record.md`.
- `Cmd::Break` now carries `expect`, the cell the app aimed at. The worker breaks nothing when the aim has moved on.
  This stops a sweep from breaking the ground behind a plant that has just gone.
- Placement unchanged: placing still goes against the block behind a plant.
- Drops: `Msg::Broke` still fires with the plant id; `loot::material_for_block` gives nothing for plants yet.

## Verified
- `cargo test --release -p terrane_core`: all pass. New: removal round trip, old saves still decode.
- `cargo test --release -p orvale`: all pass. New: sweep test, every placed sprite maps to an instabreak plant,
  a removed plant cannot be met (seed 7, first plant found near the origin).
- `cargo test --release -p terrane_app --bin terrane_app break`: the worker break tests pass.
- `cargo fmt --all -- --check`: clean. `cargo build --release -p terrane_app`: builds.

## Not verified
- Not seen running. Whether a removed plant disappears on the PC, and how the outline reads on a flower, is unchecked.
- Generation is unchanged, so no digest check was needed.
- Not done: drops, sounds and particles for plants (hooks only).

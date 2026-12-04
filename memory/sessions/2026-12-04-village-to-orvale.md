# S1: the spawn village moves out of terrane_core

## Made
- `terrane_core/src/content.rs`: `SpawnContent` trait (height, block, surface, source) and `NoSpawn`/`NO_SPAWN`.
- `WorldPlan` carries `spawn: &'static dyn SpawnContent`. `WorldPlan::new` uses `NO_SPAWN`; `WorldPlan::with_spawn`
  takes the game's content. `World::with_plan` takes a plan; `World::new` keeps the empty plaza.
- `gen.rs`, `terrain.rs`: the spawn landmark and the paving call `plan.spawn`, not `village::`.
- `gencache`: `SOURCES` lists `content.rs` (not `village.rs`); `GenCache::open` and `open_default` take the spawn
  content's source, which is folded into the cache version.
- `crates/orvale/src/village.rs` (moved, `git mv`): `Spawn` implements `SpawnContent`; `orvale::village::SPAWN`.
- Tests: the village tests moved from `terrane_core/tests/core.rs` and `village_windows.rs` to `crates/orvale/tests/`.
  `the_spawn_world_has_the_plaza_cobble_and_the_lantern` is new, to keep the core's old village check.
- Tools: `villagesheet` moved to orvale. `orvale/src/bin/digest.rs` is new: it prints a world digest per seed.
- The app (`terrane_app`) builds its worlds with `World::with_plan(... with_spawn(...))`: `worker.rs`, `player.rs`,
  and the plan in `app/mod.rs`. `capture.rs` names the game (its start pose), so it is in `KNOWN_BREAKS` for S2.
- `terrane_core/src/village.rs` is off `KNOWN_BREAKS`.

## Verified
- Digests (`cargo run --release -p orvale --bin digest`, seeds 7, 2026, 1): identical before and after the move,
  `6715839bf6940c04`, `5349a229f792f5a9`, `670b92122cd1d1f8`. Measured on Linux, 4 cores.
- `cargo test --release -p terrane_core` and `cargo test --release -p orvale`: all pass.
- `cargo test --release -p terrane_core --test boundaries`: passes.
- `cargo build --release -p terrane_app -p orvale_launcher`: builds (Linux).
- `cargo fmt --all -- --check`: clean.

## Not verified
- Not seen running. No capture preset was run, so the village's look in the app is unchecked. Run the spawn presets on the PC.
- Windows and macOS were not built here; CI's `app-windows` and `app-macos` are the check.
- The digest covers chunk blocks only (not the mesh quads that PITFALLS mentions). The mesher and renderer take the same
  blocks, so a block-digest match should carry over, but this is not checked directly.

## Next
- S2 moves `terrane_app`'s game code, including `capture.rs`'s start pose and `app/sky.rs`.
- The lighting thread (cairn steps) and the rendering thread (plaza edge) edit `village.rs`, which now lives at
  `crates/orvale/src/village.rs`. Rebase onto it; re-check the digests against the new baseline if their change alters blocks.

## Rebase onto #191 and #183 (later the same day)

- Merged origin/main (through #190 to #192). #191's cairn change followed the move into `crates/orvale/src/village.rs`.
- Digest: with the cairn hunk reverted, the digests equal the pre-S1 baseline, so #191 is the only block change.
  New baseline: seed 7 `5dc541ee561c63fc`, seed 2026 `34de49f0c5a1376a`, seed 1 `4421469debf37ec2`.
- Re-verified on the merged tree: boundary guard, `terrane_core` and `orvale` test suites, `terrane_app` and launcher builds, fmt.
- Not seen running; the cairn and lantern looks still need the PC's capture check.

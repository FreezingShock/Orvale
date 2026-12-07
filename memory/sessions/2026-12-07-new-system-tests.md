# Tests for today's new systems (7 Dec 2026)

## Made
- `crates/terrane_core/tests/river_fluid.rs`: two tests on generated rivers (seeds 7 and 2026). Finds the first river fall above sea near the origin, loads a 3 by 3 chunk window (4 chunks tall) around it, and checks the window has flowing water.
  - `settled_water_does_not_depend_on_chunk_load_order` (runs): loading the window forward and in reverse, then settling, gives the same blocks.
  - `a_loaded_river_is_already_settled` (`#[ignore]`, with the reason in its doc comment): touching every water cell and settling changes 848 cells on seed 7. This is a finding, not a fix. No engine or game file was changed.
- `crates/orvale_core/src/armour_model.rs`: test `worn_pieces_show_their_set_in_their_own_slot` for `worn_sets` and `set_index` (these had no test).
- Coverage found already in place, not changed: map batching and tile store (`terrane_app/src/map`, `terrane_core/src/map.rs`, 11 tests), creative menu (`gameplay/creative.rs`, 10), armour equip and unequip (`gameplay/slots.rs`, 13), set bonus (`gameplay/sets.rs`, 5), chest and furnace (`containers/furnace.rs` 6 tests, `containers/store.rs` round trip, `containers/mod.rs` 14), teleport and sethome commands (`commands.rs`, 15).

## Verified
- `cargo test --release -p terrane_core`: all pass; the boundary guard is included. The river_fluid load-order test passes; the settle test is ignored.
- `cargo test --release -p orvale_core worn_pieces`: passes. Full `orvale_core` suite run through `tools/quiet.sh`.
- `cargo fmt --all -- --check`: run before commit.
- `cargo clippy --release -p terrane_core --all-targets`: 1 warning, in `src/plan.rs:268` (a `match` that is an `if let`). It is in existing code and not touched here.

## Not verified
- Windows and Mac builds: CI runs them. Tests only, so no game code changed.
- `TERRANE_INPUT` regression scripts for the creative menu, teleport and armour equip: not written. The existing unit tests cover the rules, not the input path. Needs the app run, which this sandbox does not do.
- Map zoom-cache behaviour at app level: not added. Core store tests cover save and load.

## Next
- Fluid owner: decide whether generated river water or the fluid rule should move, then un-ignore `a_loaded_river_is_already_settled`. Repro: `cargo test --release -p terrane_core --test river_fluid -- --ignored`.
- Input-script coverage for the creative menu and armour equip, on a PC or Mac run.

## Input scripts run (added after the first push)
- The creative, teleport and armour-equip scripts already exist (`creative_menu.input`, `world_map_menu.input`, `pack_armour_equip.input`). No new script was written: a copy would test nothing new.
- Run under `xvfb-run -a -s "-screen 0 1280x720x24"` in the cloud, with `cheats = true` in `$XDG_CONFIG_HOME/orvale/settings.txt`, Mesa Vulkan drivers installed (without them the app panics at surface creation):
  - `creative_menu`: 6 PASS, 0 FAIL. Counts 0, 99, 198 autumn leaves and the Pack state.
  - `pack_armour_equip`: 2 PASS, 0 FAIL. Pack open and closed only.
  - `world_map_menu`: ran; the toast reads "Teleported to -43.5 63 -33.5" and the HUD matches it. The script has no position assertion, so this was checked by eye.
- Added `expect gear <slot> <item>` and `expect pos <x> <y> <z> [tol]` (`script_input.rs` parser, `app/script.rs` checks, parser test). Coordinator approved; the menu thread was told which files were touched.
  - `pack_armour_equip.input` now asserts each equip step: 7 PASS. `world_map_menu.input` asserts the teleport landing: PASS.
  - Negative check: a script with a wrong gear expect and a wrong pos expect reports FAIL on both and exits 1.

# W01: Content ids, part 2

Wave 1. Goal: finish the id work that stage S0 to S4 started (`memory/decisions/2026-12-04-content-ids.md`), so every
named thing has one canonical `orvale:` id and old saves still load.

Why: #319 made save format 2 use `orvale:` ids. Some code and tests still use bare keys. The capture preset `hud_grid`
was one of them (fixed by the 5 Dec audit PR). Find the rest.

## Owns
- `crates/terrane_core/src/ids.rs`
- `crates/orvale/src/ids.rs`, `crates/orvale/src/catalog.rs`
- `crates/orvale/src/save/codec.rs` (only the migration and key reading)

## Read first
`memory/decisions/2026-12-04-content-ids.md` (Stages, S5 and S6), `docs/game/SAVES.md`, the 5 Dec audit.

## Steps
1. Find bare keys in non-test code: `grep -rn '"[a-z_]*"' crates/terrane_app crates/orvale | grep -E 'oak_|sap|gem_|grain|sapling|_axe|_pick'`.
   List each one in the session log with its file and line.
2. For each bare key that names an item, material, gear or recipe, change it to `orvale:<key>`. Keep the reader accepting
   bare keys (aliases), as the decision says.
3. Add a test in `orvale/src/ids.rs`: every key in `catalog.rs` has a namespace, and every bare alias maps to the same id.
4. Check the save migration (`MIGRATIONS` in `save/codec.rs`) with a version 1 file that has bare keys and a version 2 file.
   The existing test covers the first. Add a case for a damaged key: it must load and not panic.
5. Do not change `VERSION`. A bump needs its own decision.

## Tests
- `cargo test --release -p orvale` (the new id and migration tests)
- `cargo test --release -p terrane_core ids`

## Capture and bench
None. This changes names, not looks. Confirm `hud_grid` and `hud_craft` still show the Oak Axe recipe and the grid is not empty.

## Done when
No bare item key is left in non-test code outside `save/codec.rs`. The migration tests pass. The session log lists the keys found.

## Not in scope
Numeric item ids (S6, only if a profile asks). The engine split (`KNOWN_BREAKS`).

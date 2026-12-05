# Block edits: raycast and saves as a delta (terrane_core)

## Made
- `crates/terrane_core/src/ray.rs`: `cast(world, origin, dir, max_dist)` returns the first solid block on a ray, its face normal, and the empty cell in front of it (`Hit::cell_in_front`). Water and air are not targets.
- `crates/terrane_core/src/edit.rs`: `Overrides`, the per-chunk delta of player edits, with encode, decode and apply. `touched(x, y, z)` lists the chunks a block change can affect.
- `crates/terrane_core/src/region.rs`: saves are now deltas (`save_edits`, `load_edits`), in `d.*.trn` files, format `TRN2`. The whole-chunk save path is removed. `encode` and `decode` for whole chunks stay, for the generated-chunk cache.
- `crates/terrane_core/src/world.rs`: `set_block` records an edit. Loading a changed chunk builds the unedited chunk, then applies the edits. `flush` writes only changed chunks. Eviction no longer writes.
- `crates/terrane_core/src/lib.rs`: exports `edit` and `ray`.
- Tests: `tests/ray.rs` (8), `tests/edits.rs` (8).
- Decision: `memory/decisions/2026/2026-12-03-edit-deltas.md`.

## Verified (Linux cloud container, no GPU, no window)
- `cargo test --release -p terrane_core`: all suites pass, including the existing save test `edits_survive_eviction_and_restart`, the generated-chunk cache tests, and the new ray and edit tests.
- `cargo build --release -p terrane_app`: builds. `main.rs` is untouched and still calls `RegionStore::open` and `World::new`, which kept their signatures.
- Clippy on the changed files: one lint (`is_multiple_of`) fixed. Other warnings were already present elsewhere.
- Tests cover: break and place persist across a restart, with neighbours loaded first; the delta holds only the changed voxels; the same edits give the same chunk in any load order and after eviction; an unedited world writes no file; a break on a chunk face changes the neighbour's mesh face count; `touched` lists face neighbours only; a damaged delta and a damaged save file do not panic.

## Not verified
- Anything in the game. No window was opened, and nothing is wired into the app, so breaking and placing blocks does not work in the game yet.
- Windows and macOS builds. CI checks them on the PR.
- Timing of edited-chunk loads and of the cold generated-chunk cache after the hash change.

## Not done, and why
- App wiring: break and place keys, the target outline, remeshing touched chunks. The coordinator said to wait for the `terrane_app` `main.rs` split to merge. It has no PR yet on `origin` (checked 3 Dec).
- Player physics (PR 96, another thread) was not touched.

## Next
- Once the `main.rs` split merges: replace the `Cmd::Dig` handler in the world worker with a raycast from the eye. Break removes the targeted block, place uses `cell_in_front`. Mark each chunk from `edit::touched` for remeshing (`sent.remove`). Draw a flat-colour outline around the targeted block. Add a capture preset.
- Decide between one-block break and the current radius-3 crater (see the decision file).
- Known gap: edits show only in the finest ring. Past it, the far levels still draw generated terrain (PITFALLS).

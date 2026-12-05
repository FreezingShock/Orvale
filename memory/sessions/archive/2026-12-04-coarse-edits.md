# Session: saved edits at coarse levels (4 Dec 2026)

Thread: "Fix silent save failures and coarse-level edits" (coordinator relay, 18:24Z, item b). Branch `claude/coarse-edits`, from origin/main (#275). Decision: `memory/decisions/2026/2026-12-04-coarse-edits.md`.

## Made

- Coarse chunks (level 1 and up) take the saved and in-memory edits that sit on their corner voxels. An edit off the corner grid shows at level 0 only. Code: `crates/terrane_core/src/world.rs` (`apply_edits` dispatch, `apply_coarse_edits`, `coarse_overlay`, `finest_box`, `live_edits_in`), `chunk()` for the memory-only path.
- `crates/terrane_core/src/region.rs`: `RegionStore::load_edits_in(lo, hi)` returns the saved edits of every chunk in a box, reading each region once.
- `crates/terrane_core/src/edit.rs`: `Overrides::cells()` iterates the block entries.
- Unit tests in `world.rs` (`coarse_tests`): a corner edit shows at its coarse voxel and nothing else changes; edits from outside the chunk's box are ignored.
- `PITFALLS.md`: the "Edits may not show past the finest ring" entry now says what does and does not show at coarse levels.
- Decision: `memory/decisions/2026/2026-12-04-coarse-edits.md`.

## Verified

- `cargo test --release -p terrane_core`: all pass, including the three new coarse tests. Boundaries test: pass.
- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p terrane_core`: the only warning is `anim.rs:461`, already on main. None in the changed files.
- End to end, with a scratch example (deleted, not committed): 48 block edits on the corners of a level-1 chunk, saved to a region store, then loaded in a new world. 48 voxels differed from the same chunk loaded without the save, at the coarse voxels the edits map to.
- `bench -- 7` (Linux container), run in turn: origin/main and this branch, three pairs. The level sums overlap (base 3.2 to 4.1 s, branch 3.4 to 3.8 s). The bench world has no edits, so this checks that the no-edit path costs nothing measurable. It does not measure the edit path.
- Coarse loads with a saved edit set (512 chunks, levels 1 to 4): 0.59 to 0.63 s with the save, 0.58 to 0.61 s without. The region reads are not visible at this size.

## Not verified

- Not run in the game. Nothing was seen on screen, on any OS.
- A coarse chunk already on screen is not re-cut when an edit lands in it. It shows the edit once it reloads.
- `World::chunk` (the shared read used for neighbour padding) applies only the edits in memory to a coarse chunk, like it already does for level 0. A coarse chunk whose edits are saved but not loaded can differ from its neighbour's padding at the seam. Not measured.
- Cost with a very large save (many regions, thousands of edited chunks) was not measured. `live_edits_in` scans every in-memory edit per coarse chunk load.

## Next

- PC check: dig a hole and a place a block on a grid corner, walk out past the finest ring, and check the hole and the block still show. Then come back and check they are still there after a restart.
- If the scan cost shows up, index the in-memory edits by region.

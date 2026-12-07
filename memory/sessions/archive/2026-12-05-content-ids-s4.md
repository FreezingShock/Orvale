# Content ids, stage S4: region files name their blocks

## Made
- `crates/terrane_core/src/region.rs`: format `TRN3` (a per-file palette of block names, then the chunk records). `BlockIds`
  (the table, the legacy names, `name_for`/`id_for`/`legacy_name`). `RegionStore::open_with(dir, ids)`; `open(dir)` keeps
  the unnamed form. `TRN2` files are read through the legacy names and rewritten as `TRN3` on flush. A chunk that can't be
  read or named flags the file as damaged (its bytes are kept), as before. Tests: a saved edit keeps its block after the
  table is reordered; a name the table lost is left out and the rest reads; a `TRN2` file reads and is rewritten; the
  existing damage tests now use the palette layout.
- `crates/terrane_core/src/edit.rs`: `removed_plants()` accessor. The in-memory format is unchanged.
- `crates/orvale/src/ids.rs`: `BLOCK_IDS` (the game's table and legacy names).
- `crates/terrane_app/src/worker.rs`: `RegionStore::open_with(…, orvale::ids::BLOCK_IDS)`.
- `docs/engine/ENGINE_NOTES.md`: the format line.
- Decision: `memory/decisions/2026/2026-12-05-region-palette.md`.

## Verified (how)
- Linux, 4 cores (not the PC): `cargo test --release -p terrane_core` passes (25 test result lines, all ok).
  `cargo test --release -p orvale` passes. `cargo check --release -p terrane_app --no-default-features` passes.
  `cargo fmt --all -- --check` clean. Clippy: no warning in `region.rs` or `edit.rs` (the one in `anim.rs` was there before).
- Digests unchanged on this branch: seed 7 `35402dc914b209fc`, seed 2026 `344c664462579be9`, seed 1 `b8f13eca0153ca6a`.
- Region bench (temporary example, removed; same workload on main and this branch): 4096 chunks, 300 edits each, 4 cores.
  - main: save 103 to 105 ms, flush 3.1 to 3.3 ms, 3,698,520 bytes, box load 49 to 55 ms.
  - this branch: save 98 ms, flush 51 ms, 3,699,912 bytes, box load 49 ms.
  - The first attempt (a name table in every chunk) measured load 68 ms and 6.3 MB, and was replaced.

## Not verified
- Not run on the PC or a real save from Nathan's machine. The `TRN2` read path is tested with a fixture, not a real old save.
- Flush is about 50 ms heavier on a 4096-chunk save. Not measured on the PC.
- Worldmap drops named edits (it opens the unnamed store). Noted in the decision.
- Not seen running; no look change.

## Next
- S5 (only if needed): player save v2 with namespaced writes. S6 (only if a profile asks): numeric ids for items.
- Check the flush time on the PC during the next autosave.

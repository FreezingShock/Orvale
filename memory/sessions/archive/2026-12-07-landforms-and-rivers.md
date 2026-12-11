# 7 Dec 2026: Terrain overhaul part 1, landforms and rivers

## Made
- New `crates/terrane_core/src/landform.rs` (listed in `gencache::SOURCES`, `pub mod` in `lib.rs`): warped broad climate,
  terrain styles, ridged noise, terraces, cell landforms (tors, buttes, spires, lakes), two river classes and their carve.
- `terrain.rs`: `base_parts` reads the climate and returns `BaseParts` (height, hills, hill scale, mountain mask, landform
  `extra`). Plains flatten into swells, woods and cold country roll more, arid land terraces, wet lowland flattens into
  marsh flats with pools, mountains are ridged. Lakes and wet flats are gated on the broad height, not the local one.
  `shape` adds the landforms (sunk near trails), the sea floor, then the rivers (trails ford them on a causeway).
  Beach biome only on a real coast (`coarse_height` below sea + 4), so river banks keep their country; palms only on
  warm shores. Snow holds on moderate slopes of cold high ground. Grass colour ramps for marsh and highland widened.
- `coarse_height` (used by the trail router) leaves out rivers and landforms.
- Salts 0xC100 to 0xC220 (spaced by 0x10, the cell sites use salt ^ 1 to 4).
- Tests: `tests/ocean.rs` beach, island and seam rules now skip river banks and inland landforms (reasons in comments);
  `tests/core.rs` grass test compares neighbours on gentle ground only (2 blocks or less), and the far-canopy test skips
  OliveLight when it is a desert ground top (it is also a leaf block). `tests/lod_match.rs` limits re-measured on the
  new world: the mean rule (#512) still beats the centre sample on every seed (5313 vs 6247, 17202 vs 23034, 5233 vs
  6227). New unit tests in `landform.rs`.
- Decision: `memory/decisions/2026/2026-12-07-landforms-and-rivers.md`.

## Verified (and how)
- `cargo test --release -p terrane_core`: all pass. `cargo test --release -p orvale_core`: all pass (446).
- `cargo fmt --all -- --check` clean.
- Digests changed, on purpose (`orvale_core --bin digest`, on main 38c0dad): seed 7 a7136f972fe7625f (was
  0554567c1d819905), seed 2026 1e509ff16a4c9dcf (was e72a0f3d6b41a19f), seed 1 232543404620f0d1 (was 15da1f15e09dfd3c).
- `bench 7`, 4-core cloud box, one thread, same session: generate 2.13 to 2.29 s on origin/main, 3.5 to 4.0 s here.
  Callgrind on a fixed set of 540 chunks (levels 0, 2, 4): 3.59 G instructions before, 5.28 G after (1.47x).
  The extra: shore sand search (more shoreline), river field, climate warp, offshore on lake beds, palms' dry test.
- `worldmap` for seeds 7, 2026, 1 and in-world captures (Xvfb, software Vulkan) on the same seeds:
  `/mnt/project-files/worldgen/`.

## Not verified
- Nothing seen on a real GPU. Software captures only.
- Cold-load time in the app on the PC (multi-threaded) not measured.
- Rivers are sea-level channels. Some stream lines close into rings, as noise middle lines do.

## Next
- PR 2: vegetation that reads the ground (glades, open meadows, tree line, spruce belt uphill, willows and gallery
  woods on banks). Patch drafted in the same thread.
- Speed: pass the climate from the height to the column in `gen::columns` (both ask for it; the small memo in
  `landform::climate` misses often once the shore search runs);
  a cheaper sand test on river banks; profile level 3 and 4 again.
- Villages, landmarks: place watch towers and obelisks on ridges and spires now that they exist.

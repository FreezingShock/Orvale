# Session: diorite and calcite in worldgen (10 Dec 2026)

## Made
- `content::Palette` gains `diorite` and `calcite`; `orvale_core::ids::terrain_palette` looks them up by name.
- Mountain rock now splits three ways (granite, andesite, diorite) by a seeded field; diorite falls back to andesite if the game has none.
- Calcite is cover on bare stone in highland, steppe and desert, where a seeded field is high (salt `0xC350`).

## Verified
- `cargo test --release -p terrane_core`: 277 passed, 0 failed.
- `cargo fmt --all -- --check`: clean. `cargo check -p orvale_core`: compiles.

## Not verified
- No captures yet (headless per-biome shots of mountain and dry cliff ground are owed).
- Generation cost: the earlier wall-clock bench showed no change; this adds one more fbm per dry column, unmeasured.

## Next
- Per-biome captures: mountain, highland, steppe, desert, forest floor, trail.

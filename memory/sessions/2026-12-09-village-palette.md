# Village palette override (9 Dec 2026)

## Made
- `Spawn::palette()` returns `ids::terrain_palette()`, so worldgen places the terrain blocks from #692 (PR #720 engine half).

## Verified
- `cargo test -p orvale_core -p terrane_core` passes.

## Not verified
- Not benched, not captured (the worldgen thread owns bench and shots).

## Next
- Worldgen thread benches and captures per biome.

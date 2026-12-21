# Dimension spike, engine side (PR 1 of the dimensions plan)

## Made
- `terrane_core::dimension`: `DimensionSpec` (id, seed, budget, optional square `Limit`, own save folder) with `open`.
- `World::set_block_raw` (write with no edit, never saved) and `World::generated_block`.
- `Respawn` / `RespawnTable` (designer table, empty by default) and `break_block`: unedited cells with an
  `Instant` rule regrow as no edit; player-edited cells never respawn (Nate, 17 Dec).

## Verified
- `cargo test -p terrane_core dimension`: 4 tests (own save folder, limit, raw write, respawn rule).

## Not verified
- Nothing visible changes; no game code calls this yet. No bench needed (no hot path touched).

## Next
- PR 2: worker swap (`active`/`parked` worlds, `dim` generation on chunk and mesh messages); check pool and
  reveal keying first.

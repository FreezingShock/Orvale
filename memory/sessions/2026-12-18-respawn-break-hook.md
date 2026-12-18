# Respawn rows wired into block breaking (PR 4 of the dimensions plan)

## Made
- `orvale_core::thinway::respawn_table(dim_id)`: the designers' per-block table for each world, empty for now. The
  Garden crop/respawn content thread fills the rows here.
- `worker::break_block` takes the world's table: a generated, never-edited block with an `Instant` row drops as a
  break and stays in place, with no edit saved. Player-placed or changed cells break for good (Nate, 17 Dec).
- `TERRANE_RESPAWN=0` turns respawning off for A/B benches only (not a player option).

## Verified
- New test `respawn_rows_keep_generated_blocks_and_never_player_ones`; the 9 break tests pass; boundary guard green.

## Not verified
- Not run in game (no rows yet, so nothing changes in play). Cost: one empty-table check per break.

## Next
- Rows from the content thread; staged blocks (plan PR 5) need the u16 id range.

# Authored world hook (Garden map support)

## Made
- `Generator::authored: Option<BlockFn>` and `World::with_blocks(f)`: every block of the world comes from a pure
  `Fn(x, y, z) -> BlockId`; coarse chunks sample each coarse cell's lowest corner. Edits, saves and the border work
  as in any world (unlike zones, which never save edits). Engine stays generic.

## Verified
- `cargo test -p terrane_core`: all pass, incl. new `authored_world_reads_its_function_and_keeps_edits`.

## Not verified
- No caller yet; the Garden hookup (garden_layout from #1587) comes next. Generation cost per chunk depends on the
  layout function: 32^3 calls per chunk. Bench when wired.

## Next
- Wire orvale_core::garden_layout into the Garden dimension's world; no gen cache for authored worlds.

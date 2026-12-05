# Region files name blocks canonically (TRN4)

Status: Decided (5 Dec 2026, coordinator's request to do block names in the region format; stage C2 of the id registry).

## Decision
- Region files are `TRN4`. Each file's palette holds canonical block names, `namespace:name` (for example
  `orvale:grass`), taken from `Names::canonical_of`.
- Reading takes either form: `Names::id_of` already accepts a bare name in the table's namespace. So a `TRN3` file
  (bare names) reads as it always did and is rewritten as `TRN4` the next time its region is saved. A `TRN2` file
  (block numbers) is read through the game's legacy name list, as before.
- The block table in code (`blocks::DEFS` names) stays bare for now. Only the file form is namespaced. The literal
  rename of the block keys in code would touch every block-name literal in the orvale crates; it is a separate stage.
- The table's ids (indices) do not change, so the world digests and the generated-chunk cache are unaffected.

## Why a bump
- A `TRN3` build reads a `TRN4` palette name as an unknown block and would drop those edits. So the bump is what keeps
  an older build from reading a newer file wrongly. An older build sees the magic as damaged, keeps a copy of the
  file's bytes before it rewrites, and does not lose the copy.
- The stability thread wants to change the region format for rewrite cost. This is the format it would take over.

## Not done here
- The literal rename of block keys in code (`blocks::DEFS`, and block-name literals across the orvale crates).
- Stat and action keys (stage D, after #285).

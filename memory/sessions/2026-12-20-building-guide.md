# Building guide (20 Dec 2026)

## Made
- `docs/world/BUILDING.md`: how a building is code, block-state table, roof/undersides rules, interiors, mistakes list, workflow. Linked from `docs/INDEX.md` and CLAUDE.md reading list.

## Verified
- Names and conventions checked against blocks.rs on main and the `with_undersides`/`inverted` code of PR #1722 (opposite-facing `_top` twin).

## Not verified
- Not compiled (docs only). Door and log-axis names in the table not grepped in full. `with_undersides` is not on main until #1722 merges.
- SkyBlock and Wynncraft sections not folded in: the build-refs folders were empty/not yet delivered.

## Next
- Fold sibling research into section 8; move the roof helper to `roof.rs` after #1722 merges.

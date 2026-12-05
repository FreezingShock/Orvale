# Literal rename: material, gear and prefix keys get the orvale: namespace

Status: Decided (5 Dec 2026, coordinator's request to do the literal rename, after the catalogue stage B in #314).

## Decision
- The content tables' keys for materials (`orvale:oak_log`, `orvale:sap`, `orvale:sapling`, `orvale:stick`,
  `orvale:gem_dust`), gear (`orvale:oak_axe`, `orvale:hearth_cloak`, the nine break tools, `orvale:seedling_charm`)
  and reforge prefixes (`orvale:swift`, `orvale:keen`) are written in the namespaced form. Every literal reference
  to them is renamed in the same change.
- Block names stay bare (`stone`, `sand`, `plank`, ...). Recipe ingredients can be a block or a material, and the
  block names are part of the region save, so they move in a separate stage with a region format bump.
- Stat keys (`grain`, `knot`, ...) and action keys (`chop`, ...) stay bare. They are the attributes and skills
  stage, which waits for #285.
- Lookups (`data::material`, `item`, `prefix`) accept the bare name too, through `ids::same_key`, so a caller that
  still uses a bare key keeps working. `Gear::new` stores the table's canonical key.

## Save format
- `VERSION` goes from 1 to 2. Version 2 writes the namespaced keys in `bag ... material`, `bag ... gear`, `equip`
  and `grid` lines.
- `MIGRATIONS[0]` (`to_canonical_keys`) adds `orvale:` to those key fields of a version 1 save. A `-` stays.
- A version 1 save still loads with no migration, because reads accept both forms. The migration makes the file
  match what this build writes.
- Older builds refuse a version 2 save (it is newer to them) and never overwrite it. Players need the build that
  reads version 2 before they play on a version 2 save.

## Not done here
- Region palette names for blocks (stage C2): they change with the region format.
- `character.rs` and `frame.rs` still hold a few bare literals (`Stack::Material` `"sapling"`, the grid preset in
  `frame.rs`). Both files are owned by #285 until it merges. Both still work: the lookups accept bare keys, and
  `Gear::new` canonicalizes gear. The stored bare material key in `character.rs` should be switched after #285.

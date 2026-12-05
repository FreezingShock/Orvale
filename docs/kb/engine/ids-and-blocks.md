# Block table, registry and content ids

## Purpose

Blocks are one byte each. The engine defines what a block definition holds and how a table of them is checked. The game
supplies the table. Saves and caches never store the byte: they store a stable name (`namespace:name`) so a reordered or
extended table does not change what an old save means.

## Key files and entry points

- `crates/terrane_core/src/block.rs`: `enum Block` (42 entries, `Air = 0`), `COLORS: [[u8; 3]; 42]`, `AIR`, `GLASS`.
  Prop-block marks (`mark_prop_block`, `prop_block_marks`, `is_prop_block`) and `is_leaf`. The header says: add a block by
  adding a line in both lists. A test checks `COLORS` against `BLOCKS`.
- `crates/terrane_core/src/registry.rs`: `BlockDef` (name, shape, material, tool class, hardness fields, colour), `Shape`,
  `Material`, `Tool` (`Tool::for_material`), `Registry` (`new` over a `&'static [BlockDef]`, `get`, `id_of`, `validate`),
  `valid_name`. A block's id is its index in the game's static list, so `defs[id]` is that block.
- `crates/terrane_core/src/ids.rs`: `ContentId` (parse and canonicalise `namespace:name`, with a bare name meaning the
  table's own namespace), `Names` (a namespace plus a static list of names: `id_of`, `name_of`, `canonical_of`,
  `validate`), `append_only` (checks that a new list extends an old one, so no id moves).
- `crates/terrane_core/src/content.rs`: `SpawnContent` and `PlantContent` traits, which the game implements.
- The game's table: `crates/orvale_core/src/blocks.rs`. The game's ids: `crates/orvale_core/src/ids.rs`. The game's catalogue of
  named things: `crates/orvale_core/src/catalog.rs`.
- Region files store names through `region::BlockIds` (see `saves.md`).

## Data flow

Game table (`orvale_core::blocks`, a static list) -> `Registry` -> the mesher and the generator use the byte ids.
Save or cache: byte -> `Names::canonical_of` -> `namespace:name` string on disk. Load: string -> `Names::id_of` -> byte.
An unknown name on load is a load error for that block, not silent air (see `region.rs`, `translate_legacy`).

## Invariants and gotchas

- Ids stay one byte. There are at most 256 blocks. Keep `COLORS` and the block list the same length.
- Append only. A name, once shipped, keeps its position in any list that saves depend on. `ids::append_only` checks this.
- The canonical name is the stable key; the number is not. Never persist a byte.
- `valid_name` restricts names to the allowed character set. Both namespace and name must pass it.
- A block that is not drawn (air, or any block only meshed in its own pass, such as water and glass) still needs a
  registry row. Water is an ordinary block (`docs/pitfalls/look-and-rendering.md`).
- Blocks used as props or leaves carry marks (`mark_prop_block`). Their marks are process-wide; do not assume an order.

## Performance mechanisms and toggles

- The block table is `const`/static; lookups are array indexing. Colours are a flat `[u8; 3]` per block, so the mesher
  reads no textures (no textures are a fixed point).
- Name lookups happen only at load and save, never per block.

## How to test

- `cargo test --release -p terrane_core` runs the unit tests in `registry.rs`, `ids.rs` and `block.rs` (find them with
  `grep -n "#\[test\]"`), and `tests/codec.rs`.
- `tests/region_read.rs` and `tests/region_edits_in.rs` cover names read back through the save path.
- Any new block: build the game (`cargo build --release -p orvale_game -p orvale_launcher --locked`) and look at it
  in a capture preset. The colour is flat; check the Orvale look against `docs/game/ORVALE_LOOK.md`.

## Related decisions

- `memory/decisions/2026/2026-12-04-block-registry.md`: blocks are data, with the registry in the engine.
- `memory/decisions/2026/2026-12-04-content-ids.md`: stable names in code, small numbers in saves.
- `memory/decisions/2026/2026-12-05-content-catalog.md`: every named thing in one list, with namespaced ids.
- `memory/decisions/2026/2026-12-05-literal-rename.md`: material, gear and prefix keys get the `orvale:` namespace.

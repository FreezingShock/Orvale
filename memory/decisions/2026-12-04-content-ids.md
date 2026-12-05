# Content ids: stable names in the code, small numbers in saves

Status: Decided (design, 4 Dec 2026, thread "Build a comprehensive ID system"). The stages below are Planned and
land as separate PRs (see Stages). Nothing in this file changes behaviour by itself.

## Why

Nathan asked for one place where every block, item, tool, prop, recipe, critter, button skill and sound has a stable
id, so adding or reordering content never corrupts an old save. A survey of `main` at b26cd65 found:

| Thing | Id today | Stored where | Risk |
| --- | --- | --- | --- |
| Blocks (`orvale::blocks::DEFS`, 66 entries) | u8 = index in the table | Raw byte per voxel in region edit files (`TRN2`, `edit::Overrides::encode`); raw bytes in gencache records | Reordering the table silently changes what old edits and cached chunks mean. Only a comment ("never reorder") protects them |
| Gencache (`terrane_core::gencache`) | Folder keyed by `generator_version()` | Cache records | Its version hashes `SOURCES` and the spawn content's source, not the block table, so a table change is not noticed |
| Engine `terrane_core::block::Block` (u8 enum) | Duplicates the first 42 entries of `DEFS` | Generation and meshing | Parity is tested, not enforced by type |
| Items, materials, stats, actions, armour, hub tiles, modes | Bare string keys (`oak_log`, `oak_axe`, `forage`, `hearth_cloak`, `workbench`, `survival`) | Player save (`player.sav`, v1) | Already stable: no number is stored |
| Sounds (`Sound::key() -> usize`), sprite templates (by name), `Plant`, `Species`, `Biome` | Index or enum variant | Not saved (`Biome` is cached as its declaration index, and the cache's version covers `terrain.rs`) | Fine while not saved |

So the real work is the two numeric stores (region edits, gencache) and making the name ↔ number link explicit.
The player save needs no number at all.

## Decisions

1. **Canonical id is `namespace:name`.** `name` follows the rule already in `BlockDef` (lowercase ASCII letters, digits
   and `_`, starting with a letter). `namespace` is the same rule. Game content uses `orvale`. The engine reserves
   `terrane` for content it owns (none yet). Examples: `orvale:oak_log`, `orvale:grass`.
2. **Bare keys are aliases.** A key with no `:` means `orvale:<key>`. Old saves and old code keep working: the reader
   accepts both forms. Writers keep bare keys until a format bump is needed for another reason.
3. **Numbers stay small and per table.** A block id is still a u8, the index in its table (at most 256 entries). A
   table of anything else gets a u16 only when a hot path needs one. Items keep their string key at the API boundary.
   No runtime number is ever written to a save without its name beside it.
4. **Saves hold names, and numbers only as a palette of names.** A region edit file gets a per-file palette: the list
   of canonical names used in that file, and each voxel refers to a palette slot. Reordering or inserting table entries
   then cannot change what a saved edit means.
5. **Caches are rebuilt, saves are migrated.** The gencache is derived data, so a table change starts a new cache folder
   (its version covers the block table). Saves are never thrown away: each format change has a migration step, and
   `MIGRATIONS` in the save codec is the place for it.
6. **The engine knows the mechanism, not the names.** `terrane_core::ids` (new, generic) holds `ContentId` parsing and
   formatting, the name check, and lookups over a `&'static [&str]` table. The name lists and the frozen legacy list
   live in `crates/orvale`. The engine receives the table it needs; it never names a block or an item. No new entry in
   `KNOWN_BREAKS`.
7. **A frozen legacy list guards the order.** `orvale::blocks::LEGACY_V1` holds the 66 names in index order as of
   b26cd65. A test requires it to be a prefix of `DEFS`: entries may be appended, never reordered, renamed or removed.
   Old `TRN2` region files are read through this list.
8. **Every reference is checked.** A test loads every recipe ingredient and product, loot drop, gear key, hub tile key,
   sprite name and block name a table or script refers to, and fails when one does not resolve. A test failure, not a
   silent drop at load time, is how a typo gets caught.

## Stages

Each stage is one PR from a fresh `origin/main`, and no stage touches a file another open PR owns (checked on 4 Dec:
#295 owns `sprites.rs`, `hub/mod.rs`, `anim.rs`; #290 owns `par.rs`, `mesher.rs`, `worker.rs`; #254 owns `inventory.rs`, `hud/pack.rs`).

- **S0 (this PR): this decision and the survey.** Docs only.
- **S1: `terrane_core::ids`.** The generic module (`ContentId`, `valid_name`, table lookups, `prefix_ok` for the
  append-only rule) with its tests. One line in `lib.rs`. No behaviour change.
- **S2: guards in `orvale`.** `LEGACY_V1`, the prefix test, uniqueness and naming tests for `DEFS`, and the reference
  checks for recipes, loot, gear, hub tiles and sprites. Tests only, plus the frozen list. No behaviour change.
- **S3: gencache follows the block table.** The game passes the table text into the cache version (one line in the
  worker's `open_default` call). Digests are unchanged (the version names a folder, not the world). Test: changing a
  name changes the version.
- **S4: region edits as `TRN3`.** New files write a palette of names; `TRN2` files are read through `LEGACY_V1` and
  rewritten as `TRN3` on the next flush. `RegionStore` takes the table at open. Old-file test with a real `TRN2` fixture.
  Benchmark: region load time before and after on the same save, with the core count written down.
- **S5 (later, Planned): player save v2** only if a change needs it (namespaced writes). It would bump `VERSION` and add a
  migration step that adds `orvale:` to bare keys. Not needed for S1 to S4.
- **S6 (later, Planned): numeric item ids** for a hot path, if a profile shows the string keys cost frames. Not before.

## Load speed and the world

Generation does not change in any stage. The digests for seeds 7, 2026 and 1 (`cargo run --release -p orvale --bin digest`)
must match before and after each PR. Region load and the cache are measured with `bench`/`parbench` (the core count and
seed are written in the session log).

## Applies to

Every thread that adds a block, item, recipe, loot drop, hub tile, sprite or save field. Add the entry to its table
(appended), give it a canonical name, and run `cargo test --release -p orvale ids` once S2 lands.

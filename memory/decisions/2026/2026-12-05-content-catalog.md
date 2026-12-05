# Content catalogue: every named thing in one list, with namespaced ids

Status: Decided (5 Dec 2026, Nathan's request for one registry over every content type; stage 2 of the id plan in
`memory/decisions/2026/2026-12-04-content-ids.md`).

## Decision
- `orvale::catalog` lists every named thing: blocks, materials, gear (tools, break tools, armour, charms), stats,
  reforge prefixes, actions (the six skills a press trains), sounds, props and critters (sprite templates). Each entry has a
  kind and a name. Its id is `orvale:<name>`.
- The name is the key the content's own table already uses. The tables are not renamed. A save's bare key (`oak_log`)
  and the canonical id (`orvale:oak_log`) name the same entry. So old saves load and nothing is migrated.
- Uniqueness: a name is unique within its kind. A name two kinds share is allowed only when the pair is declared in
  `catalog::SHARED` with its reason. Today the only one is `wheat`: the block and the sprite the ground draws for it.
  An undeclared repeat fails `catalog::clashes`, and so does a declared pair that no longer repeats.
- Recipes are not separate entries. A recipe is named after what it makes, so `plank`, `stick`, `glass`, `brick`,
  `chiselled_stone`, `lantern` and gear recipes are checked against their output's entry (a test requires every recipe
  name and ingredient to be a block, material or gear).
- Lookup for the F3 readout and `/id`: `catalog::find(text)` (bare or canonical; a shared name gives both entries) and
  `catalog::describe(text)` (one line: `orvale:wheat (block), orvale:wheat (sprite)`).

## Not decided (later stages)
- Renaming the table keys to `orvale:*` literally. That touches the data tables and every file that reads them, which
  open PRs own now. Deferred until those merge, and it would change the saves' text, so it needs the save version step.
- Done in stage B: sounds have names (`place_stone`, `break_wood`, `step_grass`, `land_snow` and so on, `Sound::name`),
  and sprites are split into `prop` and `critter` by their template kind.
- Skills and attributes (the hub's skill buttons and the stat family design). Last, because #285 owns those files.

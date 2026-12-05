# Breaking, mining, game modes and the build palette (game rules)

## Purpose

How the player changes the world: how long a block takes to break (and with what), what the held button does across a run
of blocks, what each game mode allows, and which block a placement puts down. The engine only knows block ids and the
ray. The rules are here, in the game.

## Key files and entry points

- `crates/orvale_core/src/breaking.rs`:
  - `Held` (the held tool's class and power), `held(stack)` (reads the stack in the hand).
  - `hardness(id)`, `breakable(id)`: each block's hardness and whether it can be broken at all (marble does not).
  - `break_seconds(id, mode, held)`: the time one break takes, or None for "cannot break" in this mode.
    Timed by hardness outside Creative; one shot in Creative; none in Adventure.
  - `speed_on(class)` (how much a tool tier helps on a block class). `crack_stage(progress, total)` picks the crack
    overlay stage.
- `crates/orvale_core/src/mining.rs`: holding the button. `is_instabreak(id)`, `rest_seconds(mode)` (the pause between two
  breaks in a run), and the digging state (`digging()`). When one block breaks, the next target in the run is set
  (module doc).
- `crates/orvale_core/src/mode.rs`: `GameMode` (Survival, Creative, Adventure, Spectator). Capabilities: `can_break`,
  `instant_break`, `can_place`, `stocks_blocks`, `can_fly`, `flight_locked`, `no_clip`, `can_interact`, `shows_body`,
  `uses_stamina`. The mode state (`new`, `mode`, `set`, `reset`, `drain` for change messages). `from_key`, `next`,
  `name`, `blurb`, `message`.
- `crates/orvale_core/src/palette.rs`: the build palette (number keys pick the block a placement puts down). Slot 1 is cobble,
  slot 2 is glass.
- `crates/orvale_core/src/blocks.rs`: the game's block table: name, colour, hardness, break power, light, by id (ids 0 to 41
  are the blocks as of 4 Dec; the list is append only, see `engine/ids-and-blocks.md`).
- App side: `crates/terrane_app/src/app/mod.rs` and `app/hand.rs` (the held tool), `worker.rs` `break_block` and
  `place_block` (engine side: checks reach and occupancy with `may_place` and `overlaps_player`).
- `crates/terrane_app/src/app/switcher.rs`: the G mode switcher (G opens it on the next mode, applies after a short pause;
  Escape cancels).

## Data flow

Left button held (`app/input.rs`) -> `mining` (is a block in reach, how far through the break) -> `breaking::break_seconds`
(time, given mode and held tool) -> when done, `Cmd::Break` to the world thread -> `worker::break_block` changes the block
and returns the drop -> `hud::Hud::broke` spawns the drop.
Placement: right button -> `Cmd::Place` with the palette block -> `worker::place_block` (checks `may_place`) -> the block
goes in, one stack is taken in survival (`stocks_blocks`).

## Invariants and gotchas

- Breaking rules: timed by hardness outside Creative, one shot in Creative, none in Adventure. Marble stays unbreakable.
  The cairn corner wedges stay (Nate, 3 Dec). Check all of these against `break_seconds` after any change.
- Tool tiers do not change swing speed (Nate, 5 Dec). A tier changes what the tool can break or how fast on a class,
  not how quickly the hand swings.
- Water and air are not break targets. The ray passes through them (engine `ray.rs`).
- `Cmd::Break` carries `expect`, the cell the app aimed at. If the target moved on (a plant just went), nothing breaks.
- A removed generated plant is an edit, not a block change (`engine/saves.md`).
- Adventure explores a world it cannot change. Spectator has no body, hand or hotbar, and interacts with nothing.
- The G switcher applies the chosen mode after a pause. Escape cancels; the pause is a feel choice, so check it on the PC.

## Performance mechanisms and toggles

- Break time is one function call per target; no per-frame table walk.
- The crack overlay uses a stage (`crack_stage`), so only ten overlay states exist.
- Placement and breaking send one `Cmd` each. The world thread does the work and remeshes the affected chunks (`worker.rs` `remesh`).

## How to test

- `cargo test --release -p orvale_core`: `breaking`, `mining`, `mode` and `palette` tests (find them with
  `grep -rn "#\[test\]" crates/orvale_core/src/breaking.rs crates/orvale_core/src/mining.rs crates/orvale_core/src/mode.rs`).
- `cargo test --release -p terrane_core --test ray` for picking, and `--test edits` for the edits.
- Feel and reach need a run on the PC. A capture of the placed grass view exists as `edit_place_grass` (see `capture.rs`).

## Related decisions

- `memory/decisions/2026/2026-12-03-breaking-rules.md` (status not set in the file): the breaking rules.
- `memory/decisions/2026/2026-12-03-game-modes.md`: game modes.
- `memory/decisions/2026/2026-12-03-block-edit-controls.md`: block editing controls in the app.
- `memory/decisions/2026/2026-12-04-build-palette.md`: number keys pick the block a placement puts down.
- `memory/decisions/2026/2026-12-04-break-tools.md`: pickaxe, axe and shovel in three tiers.
- `memory/decisions/2026/2026-12-03-spectator-mode.md` and `2026-12-04-spectator-mode.md`: spectator mode.

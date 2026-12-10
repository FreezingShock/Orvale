# HUD: hotbar, Pack, crafting window, drops, item titles, readout

## Purpose

What the player sees on top of the world while playing: the hotbar, the Pack (bag, gear, crafting grid and the dwarf
preview), the crafting window, dropped items on the ground and how they are picked up, the name of the held item, the
FPS plate and the F3 debug readout, and the item models drawn as icons, drops and held items. HUD logic that is pure (what
a slot may hold, what a recipe needs) lives in `orvale_core::gameplay`; this module only draws and handles pointer input.

## Key files and entry points

App (`crates/terrane_app/src/hud/`):
- `mod.rs` (about 1,700 lines): `Hud` (the per-session HUD state: drops, drags, animations, pick-up), `Drop` (a dropped
  stack on the ground), `show` (per frame), `hotbar` and `hotbar_under`, `hotbar_rect`, `paint_slot`, `paint_slot_scaled`,
  `update` (the animation and input step), `show_tip`, `draw_drops` (3D drops through `actor::Frame`), `broke` and
  `spawn_from` (what a break leaves), `merge_drops`, `pick_up`, `throw_slot` (Q: a flight in `terrane_core::toss`, stepped by `step_tosses`). `Phase`, `Drag`, `Demo` are its state types.
- `pack.rs` (about 570 lines): the Pack (E). `show`, `panel_rect`, `bag_centre`, `preview_rect`, `bag_grid` (the grid used
  by the Pack and the Hearthbook's Storage page), `bag_tooltip`, `Grid`. The panel is liquid glass with a clear cutout for
  the dwarf (`preview.rs`).
- `craft.rs`: the crafting window. Opened from the Pack's crafting button. A search bar filters `recipe::all()`. A click
  crafts from the bag (`craft`). `show`, `paint_button`.
- `preview.rs`: the dwarf shown in the Pack. The head follows the pointer; the body turns a little after.
- `readout.rs`: the top-left debug readout. The coordinate plate is on top; under it the FPS plate, which F3 grows into a card or a two-column panel (`fps::Preset`: FPS only, Compact, Full). `Layout::build` makes the rows from an `Info` four times a second and on a preset change; `show(ctx, meter, layout, look, info)` paints them; `Layout::step` eases the size. Pure helpers: `block_of`, `chunk_of`, `speed`, `state`, `coords`, `clip`.
- `fps.rs`: `Preset`, the FPS plate's `FpsMeter` (smoothed frame time, CPU and display-wait ms, the history and its stats) and `paint_header`, the plate's top row, in the shared plate style.
- `frame_graph.rs`: the ring of the last 240 frame times: graph bars, the scale steps, the 1% low and the worst frame. No allocation per frame; the sorting stats run on the readout's 4 Hz tick.
- `item_title.rs`: the name of the selected hotbar item, shown when the selection changes, then faded. `ItemTitle::update`,
  `lift` (moves the sprint bar out of the way), `pin`.
- `model.rs`: every item's look in three places, from one model per item (`orvale_core::item_look`): the icon (`icon_pixels`,
  `texture`, `paint_icon`), the spinning drop (`drop_mesh`), and the held model (`view`, `boxes`). `colour` for a stack.

Game data (`crates/orvale_core/src/`): `gameplay/slots.rs` (what a drop may do, `apply`, `source_stack`, `bag_of`),
`gameplay/inventory.rs` (bag and hotbar), `gameplay/recipe.rs` (recipes; `from_grid`, `craft`, `matching`),
`gameplay/tip.rs` (tooltip text), `gameplay/kind.rs` (the caps footer), `gameplay/rarity.rs` (name colour and glow),
`item_look.rs` (the model boxes).

## Data flow

Input (pointer and keys, `app/input.rs`) -> `hud::show` (egui widgets, which call `orvale_core::gameplay::slots::apply` to move
stacks) -> `Profile` changes. Breaking a block (`hud::Hud::broke`) or dropping a stack (`spawn`) creates a `Drop`; each
frame `update` moves drops (gravity, a spring from `terrane_core::spring`) and `pick_up` takes any drop near the feet into
the bag. Drawing: egui for the 2D panels; `draw_drops` and the held model use `actor::Frame` for 3D boxes.

## Invariants and gotchas

- The drop rules are pure. The HUD asks `slots` what may move where; the HUD does not decide rules itself.
- Each item has one model; icon, drop and held item come from it, so they always agree (decision 2026-12-04, item models).
- The item title's lift shares space with the sprint bar; change both together.
- Items on the ground are not saved (see `game/player-save-and-settings.md`).
- The FPS plate and the F3 panel are one plate (10 Dec): the FPS row is its header and F3 steps its preset. Rows are cached in `Layout`; do not format strings in `show`. GPU ms comes from the pass timer, which is off by default (a PC run saw p99 spikes with it on, 10 Dec). `TERRANE_GPU_TIME=f3` arms it only while the preset is Compact or Full (`gpu_time::GpuTimer::arm`); `=1` arms it always and prints medians. The coordinates plate stays above in every preset. Decision: `memory/decisions/2026/2026-12-10-debug-plate-presets.md`.
- Crafting previews should require the real counts (Nate approved 4 Dec). A recipe needs a drop source for each
  ingredient (`docs/pitfalls/items-and-recipes.md`).
- `hud/` names the game (it is on `KNOWN_BREAKS`). New HUD text and rules go in `orvale` where they can, not here.

## Performance mechanisms and toggles

- Icons: `icon_bake.rs` draws a box model to a small image on the CPU. The drop mesh is shared through an `Rc`
  (`drop_mesh`). Whether icon textures are cached per kind is inferred; check `model.rs::texture` before relying on it.
- Drops merge (`merge_drops`). Per the 4 Dec project notes, far drops are culled (#262); confirm in `draw_drops`.
- `TERRANE_ICON_SHEET=<file>` writes every item icon into one sheet for review (`model.rs`).

## How to test

- `cargo test --release -p orvale_core` covers the gameplay rules: `slots`, `inventory`, `recipe`, `tip`, `rarity`, `item_look`
  (each has tests; find them with `grep -rn "#\[test\]" crates/orvale_core/src/gameplay`).
- `cargo test --release -p terrane_app` covers `hud/` helpers (readout rows, item title, preview).
- The Pack's open and close is `Hud::pack_motion` (a `motion::Tween`, set with `Hud::set_pack_open`). The Pack rises 28 px and
  fades with its glass layer; the bag rows come in one after another. The Pack is drawn while that motion runs. Its rows
  are recorded where they are drawn, so drops hit the rows the player sees.
- Look: capture `hud_chat_box`, `hud_drops_close`, `hud_tip_tool`, `fps_compact`, `fps_debug`, `fps_aim`, `item_feel`
  (`rendering/capture-and-profiling.md`). Drops and feel need a run.

## Related decisions

- `memory/decisions/2026/2026-12-03-hud-pack-drops.md`: hotbar, Pack and item drops.
- `memory/decisions/2026/2026-12-04-item-models.md`, `2026-12-04-item-rarity-and-tooltips.md`
- `memory/decisions/2026/2026-12-04-crafting-recipes.md`: one recipe list for the grid, the window and the Recipe Book.
- `memory/decisions/2026/2026-12-04-chat-beside-hotbar.md`
- `memory/decisions/2026/2026-12-04-pack-glass-cutout.md`
- `memory/decisions/2026/2026-12-04-item-feel-tuning.md` (Temporary)

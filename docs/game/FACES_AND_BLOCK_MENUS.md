# The Pack, Hearthbook and Creative faces, and block menus

Status: as of `main` at c7b50cf (10 Dec 2026). Facts checked by reading the code. Not seen on a GPU or a Mac.

## One sheet, three faces

The Pack (E), the Hearthbook and the Creative menu are one liquid-glass sheet that morphs between three faces. The
sheet is one panel; the faces are its contents.

- **Faces:** `crates/terrane_app/src/hud/mod.rs`, `enum Face { Gear, Book, Creative }`. `Gear` is the Inventory face, the
  one the Pack opens on. `Book` is the Hearthbook. `Creative` is the creative menu.
- **Drawing:** `crates/terrane_app/src/hud/pack.rs` draws the sheet and the faces. The face is chosen in `app/frame.rs`
  (the Creative face is opened around line 894). Faces are listed in `pack.rs` around line 407 to 429.
- **The Inventory face:** gear slots down the left, one above another, with a cutout that shows the dwarf beside them. The
  2 by 2 crafting grid sits top right with its output beside it (see `RECIPES.md`). Below, the bag and the hotbar are one
  grid of nine columns: three bag rows, a gap, then the hotbar row. The crafting button opens the crafting window.
- **The Workbench:** the 3 by 3 grid of nine real slots (`BENCH_CELLS` in `slots.rs`), part of the same 13-cell set.
- **Creative:** shows every recipe and item. Its drawing is `crates/orvale_game/src/menu/creative.rs` and the rules are in
  `crates/orvale_core/src/gameplay/creative.rs`.
- **Hearthbook:** the Book face. Its pages are in `crates/orvale_game/src/menu/book/` (see `HEARTHBOOK.md`).

The Hearthbook hub's `book.rs` `tooltip` is the one known duplicate painter (`docs/kb/PATTERNS.md`). Do not add another;
use `menu/tooltip.rs`.

## Block menus (chests and furnaces)

- **Rules and data:** `crates/orvale_core/src/containers/mod.rs`. A block that opens a menu names its `Kind`
  (`Chest` or `Furnace`). The kind's `Layout` is the data the panel draws: a title, a list of slots, each with a filter
  and a position, and, for a block with a smelting process, its input, fuel and output slots.
- **Layouts:** `CHEST_LAYOUT` and `FURNACE_LAYOUT`.
- **Filters:**
  - `Filter::Any` takes any material.
  - `Filter::Fuel` takes only fuel (`furnace::FUELS`).
  - `Filter::TakeOnly` takes nothing from the player. The block fills an output slot itself.
- **Limits:** a container stack is materials only, up to `STACK_LIMIT` (99) per slot. Gear stays in the bag.
- **Shift-click:** from the bag, the item goes into slots whose filter accepts it. It tops up partial stacks first, then
  fills the first empty accepting slot. From a container slot, it goes to the bag.
- **Saving:** the block contents are a per-world file, `saves/seed_<n>/containers.dat`, next to `player.sav`
  (`containers/store.rs`). The saver only writes when a container changed (a dirty-checked saver, commit af1accb).
- **Adding a block menu:** add a `Kind` and a `Layout`. The module comment says nothing else in that file changes.
  The panel drawing is in `crates/terrane_app/src/hud/`.
- **Panel (12 Dec):** `crates/orvale_game/src/menu/container.rs`, opened by `Hud::use_block(id, cell)` on a right-click and
  drawn in the shared well (`Face::Station`, `Hud::container_at`). Contents live in `Hud::containers`; all furnaces tick in
  `App::frame` (`furnace::tick_all`); saved with the player autosave. Shift-click in the bag goes in via `hud::shift_click`.
  Scripts: `containers_chest.input`, `containers_furnace.input` (delete `saves/` first).
- **Not checked:** the panels on a real GPU or a Mac, and a real save and reload of `containers.dat`.

## Checks

- `cargo test --release -p orvale_core` covers the container rules and the Creative and Pack data.
- Capture presets for the Pack, the Creative face and the Hearthbook are in `docs/REFERENCE.md` (`hud_*`, `creative_*`).
  The creative open capture is in the project files (folder `block-icons/`, file `creative_open_after.png`).

## Next improvements

- Look at all three faces on the PC (GPU). The morph between faces is animated and was not checked on a GPU.
- Look at the chest and furnace panels on the PC and the Mac, including the furnace bars.
- Decide whether shift-click should also top up the 2 by 2 grid (a Minecraft detail that the memory notes say is not built).

## Station blocks (12 Dec 2026): crafting table, anvil, enchanting table

- **Blocks:** `blocks::STATION_DEFS` (last in the table). Rules: `crates/orvale_core/src/gameplay/station.rs`.
- **Opening:** right-click calls `Hud::use_block` (`input.rs` `on_place`). The crafting table turns the Hearthbook to its
  Workbench page; the others open `Face::Station`, which shares the creative well (`Hud::station_shown` picks what the
  well draws). Crouching with a block in hand builds instead.
- **Drawing:** `crates/orvale_game/src/menu/station.rs`, reached through the game's `creative` hook.
- **Anvil:** reforge (pick gear, cost, button). **Enchanting table:** rows from `station::enchant_offers`, empty until
  the enchants rules are wired. Scripts: `station_blocks.input`, `station_blocks_art.input` (delete `saves/` first).

## Menu size (13 Dec 2026)

A block menu no longer takes the creative grid's full height. The shared well eases to the open menu's own height (`hud::pack::menu_height`: chest 240, furnace 198, anvil 264, enchanting table 320 px; the grid keeps `CREATIVE_EXTRA`). On a short window the room is capped as before, so the change shows on taller windows (script `menu_fit_*.input` at 1280x860; `TERRANE_MENU_FIT=off` keeps the old size for a before and after).

## One name per family

`variants::family_key` maps a block's key to its family (`thatch_stair_north_top` to `thatch_stair`, `chest_open_w` to `chest`, `lantern_wall_e` to `lantern`, `birch_x` to `birch`). The item list, tooltips, hotbar title and the look-at plate show that family's name, and the creative list holds one item per family (`models::is_variant`). Keys in saves, recipes and `/give` do not change.

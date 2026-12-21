# Hearthbook (the Pack's book)

## Purpose

The Hearthbook is the Pack's second face. The Pack (E) is one glass panel over the bag and hotbar; its top part shows
either gear and crafting (E) or the Hearthbook (M). One key opens the Pack on its face, the header chip (the other face's name and key)
(Gear, Hearthbook) swap between them, and the swap is one motion: the gear well shrinks toward the bag while the book's
well grows down from the top and the sheet grows taller upward, so the bag never moves. Every slot in the book is the
Pack's slot (50 pt, 6 pt gap, nine across). The data behind it is pure game logic in `orvale_core::hub`.

## Key files and entry points

- `crates/terrane_app/src/hud/pack.rs`: owns the panel. `faces(base, extra, swap)` gives the sheet and the two wells
  (pure, tested). `show` draws the sheet, the header (`header`, icons in `hud/icons.rs`), the gear face (`gear_face`, clipped to its well and sinking as it
  shrinks) and calls the game's book for the second well. `BOOK_OPEN_SECS`, `BOOK_CLOSE_SECS`, `BOOK_EXTRA`.
- `crates/terrane_app/src/hud/mod.rs`: `Hud::book_open`, `Hud::book_t` (a `motion::Tween`), `Hud::set_book_open`,
  `Hud::book_act` (what the book asked for: Options, Close). `hud::show` takes the game's book as a closure.
- `crates/terrane_app/src/game.rs`: the seam. `Game::book`, `book_back` (Esc steps back a page), `book_reset`,
  `open_options`; `BookFrame` (the room, the visible clip, the alpha, whether clicks are live) and `BookAct`.
- `crates/terrane_app/src/app/input.rs`: M is `toggle_book`, E is `toggle_pack`, Esc steps back inside the book first.
- `crates/orvale_game/src/menu/book.rs`: the book. `Book` (page, page-change tween, Hearth Level ring tween),
  `BookPage` (Main, Tile, Track), `main_layout`, `main_view`, `page_view`, `track_view`, `head`, `tooltip`, and the
  HUD's bottom-right buttons (`hud_buttons`). `Book::draw` is the entry point.
- `crates/orvale_game/src/menu/book/calendar.rs`: the Calendar page (season ribbon, day grid, day card, clock strip); data in `orvale_core::calendar`. `Book.cal_season` and `Book.cal_day` hold the shown season and day (cleared on open). Capture `hud_book_calendar`, with `+tip100` (first day), `+tip140` (Spring on the ribbon).
- `crates/orvale_game/src/menu/book/quests.rs`: the Quests page (board and card); data in `orvale_core::hub::quests`. `Book.quest` is the quest on the card.
- `crates/orvale_game/src/menu/book/companions.rs`: the Companions page (Pets tile): the pen (the shared pouch, `Profile::pouch = Companions`; a plain click picks who is at your side) and the side column. Data `orvale_core::gameplay::companion`, models `orvale_core::companion_forge`; `talismans::capacity_pill` and `talismans::draw_piece` are shared.
- `crates/orvale_game/src/menu/book/rewards.rs`: the reward page under a Collections milestone or a skill level (`BookPage::Reward(rewards::Of)`); data in `orvale_core::hub::rewards`. Back goes to the material or the level track; a recipe opened from it comes back to it.
- The Map tile has no page: a click returns `BookAct::Map`, and the window shuts the Pack and opens the fullscreen map.
- Game data (`crates/orvale_core/src/hub/`): unchanged. `Tile`, `page`, `hero`, `badge`, `tile_lines`, `skills`.

## Data flow

Profile -> `hub::page(tile, profile)`, `hero`, `badge`, `tile_lines` -> `book.rs` draws slots -> clicks come back as a
`Nav` (page change) or a `BookAct` (Options, Close). The window sets the world clock each frame (`Game::set_hub_time`)
for the Calendar page.

## Invariants and gotchas

- The book is laid out at full size in `BookFrame::rect`, glued to the well's bottom edge, and clipped to `BookFrame::clip`,
  so it slides down into view as the well grows. It must fit 256 pt tall (the well with no extra growth) and uses
  the extra height only to space rows (`main_layout`).
- Pages change vertically: the new page rises into place. Nothing slides sideways.
- A slot is its icon and a short tag. Names, blurbs and numbers are in the tooltip. Do not put long text on a slot.
- The book takes clicks only while `BookFrame::live` (the swap has finished). While it moves nothing lights.
- The Storage tile is gone from the main page: the Pack's own bag is always below the book. Heirlooms is gone too (12 Dec), and Waystones became Map.
- The Hearth Level ring is drawn in `hearth_ring`; its fill eases in from `Book::reset`.
- Your Profile must not name Hearth Level (its badge, its page chips and its banner). A test for this is not yet written.
- Sprites are 12 by 12, with a fixed palette. New colours and type come from `orvale_core::theme`.
- `orvale_core::hub` has no drawing code by rule.

## How to test

- `cargo test --release -p orvale_game` (the book: every slot, every page and track, back, no clicks while swapping) and
  `-p terrane_app hud::pack` (the wells always fill the room).
- Look: capture `hud_book`, `hud_book_<tile key>` (`hud_book_skills`), `hud_book_track_<skill>` (`_2` for levels 26 to 50),
  `hud_book_swap_<percent>` for the swap held part-way, and `+tipN` or `+tiphead` for a held tooltip.

## Related decisions

- `memory/decisions/2026/2026-12-06-hearthbook-in-the-pack.md`: this design.
- `memory/decisions/2026/2026-12-06-hearthbook-main-layout.md`: the tile order (Storage and the blank row changed).
- `docs/game/HEARTHBOOK.md`: the design note (game content).
- Bestiary (13 Dec): `BookPage::Family`, `Mob`, `BeastMilestones`, plus `rewards::Of::Tier` and `Of::Bestiary`. Slots carry `Slot.bestiary: Option<hub::bestiary::Link>`, so a locked (unmet) slot still clicks through (`beast_page`). Tooltip reward rows may open with `SlotReward::Head` (a green section line; the "Rewards" title is then skipped) and hold `SlotReward::Line` (tagged text). Data `orvale_core::hub::bestiary`, rules `gameplay::bestiary`; `docs/game/BESTIARY.md`. Main rows 7 / 3 / 3.
- Recipe viewer (10 Dec): `BookPage::Item(key)`, `Book.viewer: viewer::State` (query, stars, tab, card, trail), pages in `menu/book/viewer.rs`, data in `orvale_core::hub::viewer`. `go()` keeps the item trail; `back()` pops it. Stars set through `Nav.star`. A search hit from the options menu lands via `Book::land_on` and `Act::OpenBook` (`menu/recipe_hits.rs`). `Hud.menu_typing` makes the app swallow keys while the book's search box has the keyboard. Decision: `memory/decisions/2026/2026-12-10-recipe-viewer.md`.
- Your Bags (18 Dec): the Talismans tile is `Your Bags`. `BookPage::Tile(Talismans)` is a two-slot picker (`hub::bags::home`); `BookPage::Bags(bags::Page)` is the pouch (`menu/book/talismans.rs`), the Sack of Sacks or one sack, drawn with `page_view` and `bags_spec` (footer `FootSlot::Insert` and `Pickup`; `Slot.bag` links; `Nav.bag` applied to `Profile::sacks` after the draw). Rules and numbers in `orvale_core::gameplay::sack`. Captures `hud_book_bags_*` (`+sacks` fills demo contents).

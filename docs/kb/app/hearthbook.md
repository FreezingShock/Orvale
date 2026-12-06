# Hearthbook (the in-game hub menu)

## Purpose

The Hearthbook (called "the hub" in code) is the game's central menu, opened with M (rebindable). One grid of tiles, each
opening a page of icon slots. The data behind it (what each tile shows, the level track, the progress numbers) is pure
game logic in `orvale_core::hub`. The drawing and the input are in the game crate's `menu/hub.rs`. It is the main surface the
player uses to read skills, the bag, recipes, and the world clock.

## Key files and entry points

Game data (`crates/orvale_core/src/hub/`):
- `mod.rs` (about 1,470 lines). Data only, no drawing.
  - `enum Tile` (13 tiles: `Level`, `Profile`, `Skills`, `Collections`, `Recipes`, `Quests`, `Calendar`, `Warps`,
    `Crafting`, `Storage`, `Pets`, `Talismans`, `Prestige`). `Tile::from_key`, `Tile::sprite`.
  - `Slot` and `PageView`: what one slot on a page shows. `page(tile, profile) -> PageView` builds a whole page (the
    largest function in the file).
  - `HearthLevel`, `hearth_level(profile)`: the Hearth Level in the centre, with `progress(xp)` for its bar.
  - `collection_tier(count)`, `skill_level(profile, action)`, `heirloom_seeds(profile)`, `badge(tile, profile)` (the small
    number on a tile), `tile_lines(tile, profile)` (the text lines for a tile).
  - `LevelState`, `LevelSlot`: one level on a skill page.
- `skills.rs`: the Skills page. `HubSkill` (seven skills, each with its sprite, blurb and milestones), `overview`, `track` (50 levels),
  `half_range` (levels 1 to 25 and 26 to 50) and `level`/`progress`. Enchanting and Carpentry have no button, so they read 0.
  - `set_now` and `now`: the world clock the calendar page shows.
  - `hero(tile, profile)`: the large picture on a page.
  - `sample_profile()`: a demo profile for captures.
- `sprites.rs` (about 750 lines): the 12 x 12 pixel sprites, one character per pixel, Orvale palette only. The menu draws
  each with a dark outline and a lit top-left edge.
- `hub/` tests live with the module; find them with `grep -n "#\[test\]" crates/orvale_core/src/hub/mod.rs`.

Game menu (`crates/orvale_game/src/menu/`):
- `hub.rs` (about 1,750 lines): the grid of bevelled tiles, the page morph, the hover tooltips, the Hearth Level ring tile
  (`hearth_ring`), the Your Profile big slot, the skill pages, Back and Close. Its page-change tween is not `menu/morph.rs`, which the module doc scopes to the
  pause-family panels (inferred; check `hub.rs` before you assume a shared tween).
- `hub_storage.rs`: the Storage page body. It draws the player's real bag and hotbar with the HUD's own grid
  (`hud::pack::bag_grid`), so clicks here act on the real inventory.

App glue: `Game::open_hub`, `hub_close`, `hub_showing`, `set_hub_time` (`terrane_app/src/game.rs`). The window lends the
profile to the hub each frame (`MenuIo::lend`). Captures keep the sample profile.

## Data flow

Profile (`orvale_core::gameplay::Profile`) -> `hub::page(tile, profile)` and `hero`, `badge`, `tile_lines` -> `hub.rs` draws
tiles and slots -> clicks come back as `Act`s or as changes to the lent profile (Storage writes through `bag_grid`).
Clock: the window calls `set_hub_time` every frame, so the calendar page is live.

## Invariants and gotchas

- The main page follows the 6 Dec layout (`memory/decisions/2026/2026-12-06-hearthbook-main-layout.md`): Your Profile is the
  big slot (`HUB` in `hub.rs` lists the other 14 cells), and the Hearth Level is the ring tile in the middle of row two. The
  code wins for what exists now: `HUB` and `HUB_ROWS` in `hub.rs`.
- Hub slots are `HUB_CELL` (96 px) with `HUB_GAP` (10 px): seven fit the 820 px sheet only at that size. Pages keep `CELL` (106 px).
- The Hearth Level ring is drawn in `hearth_ring` (`hub.rs`), not by `slot`. Its fill eases in from `menu.hub_opened`; a capture
  has no open time, so it draws full.
- Your Profile must not name Hearth Level (its badge, its page chips and its banner). A test for this is not yet written.
- Sprites are 12 by 12, with a fixed palette. A new sprite must use Orvale palette colours only.
- The hub is an Orvale look surface. New colours and type come from `orvale_core::theme`, not from literals.
- `orvale_core::hub` has no drawing code by rule (its module doc). Keep it that way so `cargo test -p orvale_core` covers it.
- Lending the profile means Storage edits the real bag. A bug in `bag_grid` is a bag bug.

## Performance mechanisms and toggles

- The page is computed from the profile on demand (`page`), not stored; cost grows with the page, not the world.
- Sprites are static tables; no textures.
- Page tweens are spring-driven. `morph.rs` has the mechanism for the pause family; the hub's own tween is in `hub.rs`.

## How to test

- `cargo test --release -p orvale_core` (hub data, levels, tiers and badges).
- `cargo test --release -p orvale_game` and `-p terrane_app` for the menu code (inferred from the menu modules having
  tests; check with grep).
- Look: capture `button_line`, `button_close`, `button_plaza` and the menu presets with `+glass` (see
  `rendering/capture-and-profiling.md`). The `gallery` preset shows every control state.

## Related decisions

- `docs/game/HEARTHBOOK.md`: the design note (game content).
- `memory/decisions/2026/2026-12-04-button-line.md` (status not set in the file): the button line at the hub.
- `memory/decisions/2026/2026-12-04-crafting-recipes.md`: one recipe list for the grid, the window and the Recipe Book.
- `memory/decisions/2026/2026-12-05-skill-stat-model.md`: stats grouped by skill, which the skill pages show.
- `memory/decisions/2026/2026-12-06-hearthbook-skills-pages.md`: seven skills, the 5+2 page, the 50-level skill pages and the breadcrumb.
- `memory/decisions/2026/2026-12-05-digest-baseline-buttons.md`: the button pad changed the spawn village.

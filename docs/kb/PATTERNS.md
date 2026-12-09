# Patterns: use the existing piece

Before you write a painter, a helper, a timing or a generator, look here. Each row names the shared piece, what it is for,
and the duplicate it prevents. If the piece is missing something you need, add it to the shared module in your PR. Do not
copy it. `sh tools/check_drift.sh` reports a new tooltip-style painter outside the shared module.

Paths are as of `main` on 8 Dec 2026. Grep for the name to confirm before you rely on it.

## Menus, panels and tooltips (Orvale game and launcher UI)

| Need | Use | Prevents |
| --- | --- | --- |
| Any tooltip: where it goes | `crates/terrane_app/src/menu/tooltip.rs` `follow_pos` | A second placement rule that lags or snaps |
| Any tooltip: the plate | `menu/plate.rs` `tooltip_plate`, `fill_bevel`, `stroke_bevel` | A second bevel or outline |
| Eight-point chamfered outline of a box | `crates/terrane_core/src/chamfer.rs` `chamfer_corners` | A second corner-cut list (`map/draw.rs` now uses it; the launcher's `bevel_points` still has its own copy, see the 9 Dec audit) |
| Tooltip rows: header, rule, pill, stat row | `menu/tooltip.rs` `header`, `rule`, `pill`, `stat_row`, `sparkle` | A second stat layout |
| Panel fill with no glass, or with glass | `menu/plate.rs` `panel`, `well`; `menu/look.rs` `panel_frame`, `panel_box`, `chamfer_fill` | A second chamfer maths |
| Buttons, toggles, sliders, tabs, headings | `menu/widgets.rs` `button`, `toggle`, `slider`, `tab`, `heading` | A button with its own hover |
| Scrollable area and scrollbar | `menu/scroll.rs` `area`, `bar`, `wheel_px` | A second wheel step |
| Colours, Orvale fonts | `menu/look.rs` `color`, `alpha`, `mix`, `display`, `body_font` | A hex value typed into a panel |
| Sunset backdrop, cairn mark, logo lockup | `menu/look.rs` `sunset`, `cairn`, `lockup_horizontal`, `logo_mark` | A redrawn logo |
| Liquid morph, glass sheet | `menu/liquid.rs`; `crates/terrane_ui/src/glass.rs` | A second glass pass |
| Any open, close, slide, reveal timing | `crates/terrane_ui/src/motion.rs` (`FAST`, `BASE`, `SLOW`, `CLOSE`, `Tween`, `stagger`, `spring`) | A new duration per panel |
| Each element of a surface coming in (fade and rise, word by word) | `crates/terrane_ui/src/reveal.rs` (`Beat`, `words`) | A second fade loop |

Known duplicates still in the tree (in `drift-baseline.txt`, to fold into the shared module later):
`crates/orvale_game/src/menu/book.rs` `tooltip` (the Hearthbook hub tip) and `crates/terrane_app/src/hud/pack.rs` `bag_tooltip`. Read
them before you add a third.

## Game data, items and icons

| Need | Use | Prevents |
| --- | --- | --- |
| Item look (tool, sword, material model) | `crates/orvale_core/src/item_look.rs`, `item_forge.rs` | A new icon per screen |
| Icon in a menu or slot | `crates/orvale_core/src/icon.rs`; `crates/terrane_app/src/hud/icons.rs` | A second icon painter |
| Block face pixels, code-generated | `crates/terrane_core/src/art.rs`, `art_paint.rs` (`paint`) | An image texture file (not allowed) |
| Armour model | `crates/orvale_core/src/armour_model.rs` | A second armour shape |
| Model blocks (lantern and later) | `crates/terrane_core/src/model.rs`, see `memory/decisions/2026-12-07-model-blocks.md` | A special case in meshing |
| Palette and colour constants | `crates/orvale_core/src/palette.rs`, `crates/terrane_core/src/color.rs` | Duplicate RGB values |

## Engine, world and tests

| Need | Use | Prevents |
| --- | --- | --- |
| Deterministic randomness | Hash of seed and world position (`crates/terrane_core/src/gen.rs`, `salt.rs`) | Generation that depends on load order |
| A speed change that must not change the world | `cargo run --release -p orvale_core --bin digest` (`crates/orvale_core/src/bin/digest.rs`) | "Faster" that quietly changes terrain |
| Biome registration | `docs/pitfalls/worldgen.md` (the four places); `crates/terrane_core/src/gencache.rs` `BIOMES` | A biome missing from the cache |
| Capture a screen for review | `TERRANE_CAPTURE=preset:<name>` (`crates/terrane_app/src/capture.rs`), list in `docs/REFERENCE.md` | Ad hoc screenshot code |
| Scripted clicks and keys | `TERRANE_INPUT` (`docs/workflow/scripted-input.md`) | A hand-typed repro |
| Engine files that name the game | `crates/terrane_core/tests/boundaries.rs` `KNOWN_BREAKS` | The game name spreading into the engine |
| Timing numbers | The bench binaries and their names in `docs/REFERENCE.md` | A timing with no machine or seed |

## Process

| Need | Use | Prevents |
| --- | --- | --- |
| Run a build or test with a short log | `tools/quiet.sh <label> <cmd>` | A full log in the thread |
| Find a decision or session by keyword | `tools/memory_index.sh decisions <kw>` | Reading whole folders |
| Add a lesson | `tools/lesson.sh <area> ...` and `docs/workflow/retro.md` | Repeating a known trap |
| Check for drift | `sh tools/check_drift.sh` (CI runs `--strict`) | Stale paths, second painters, old names |

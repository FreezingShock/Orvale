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
| Eight-point chamfered outline of a box | `crates/terrane_core/src/chamfer.rs` `chamfer_corners` | A second corner-cut list (`map/draw.rs` and the launcher's `bevel_points` both use it) |
| Tooltip rows: header, rule, pill, stat row | `menu/tooltip.rs` `header`, `rule`, `pill`, `stat_row`, `sparkle` | A second stat layout |
| Panel fill with no glass, or with glass | `menu/plate.rs` `panel`, `well`; `menu/look.rs` `panel_frame`, `panel_box`, `chamfer_fill` | A second chamfer maths |
| Buttons, toggles, sliders, tabs, headings | `menu/widgets.rs` `button`, `toggle`, `slider`, `tab`, `heading` | A button with its own hover |
| Many moving figures (creatures, later townsfolk): models at two levels of detail, culling, blob shadows, hit flash, health bars and damage numbers | `crates/terrane_app/src/crowd.rs` `Crowd`, `draw`, `overlay_ui` | A second figure loop or a second health bar painter |
| A creature's body: collision, step up, swim, knockback, ledge probe | `crates/terrane_core/src/entity.rs` `Body`, `probe`, `ray_box` | A second physics step beside the player's |
| Scrollable area and scrollbar | `menu/scroll.rs` `area`, `bar`, `wheel_px` | A second wheel step |
| Rich tooltip section (level plate, cost cells, chips, pips, tiers, hints, swatches) | `orvale_core::gameplay::tip_blocks` (data, builders) drawn by `crates/orvale_game/src/hud_tip_blocks.rs` | A bespoke painter per item kind |
| Colours, Orvale fonts | `menu/look.rs` `color`, `alpha`, `mix`, `display`, `body_font` | A hex value typed into a panel |
| Sunset backdrop | `menu/look.rs` `sunset` | A second sky |
| Brand title (name and sword) | `crates/orvale_game/src/menu/brand.rs` `title`; art from `brand/logo/build_logo.py`; rules `brand/STYLE.md` | Text or shapes that redraw the logo |
| Liquid morph, glass sheet | `menu/liquid.rs`; `crates/terrane_ui/src/glass.rs` | A second glass pass |
| Any open, close, slide, reveal timing | `crates/terrane_ui/src/motion.rs` (`FAST`, `BASE`, `SLOW`, `CLOSE`, `Tween`, `stagger`, `spring`) | A new duration per panel |
| Each element of a surface coming in (fade and rise, word by word) | `crates/terrane_ui/src/reveal.rs` (`Beat`, `words`) | A second fade loop |

The drift check still lists one painter in `drift-baseline.txt`: `crates/orvale_game/src/menu/book.rs` `tooltip` (the
Hearthbook hub tip). It is built on the shared plate, `follow_pos` and `timed_reveal`; only its row layout is its own
(audit, 11 Dec). Read it before you add another tooltip.

## Game data, items and icons

| Need | Use | Prevents |
| --- | --- | --- |
| Item look (tool, sword, material model) | `crates/orvale_core/src/item_look.rs`, `item_forge.rs` | A new icon per screen |
| Icon in a menu or slot | `crates/orvale_shell/src/icon.rs`; `crates/terrane_app/src/hud/icons.rs` | A second icon painter |
| Block face pixels, code-generated | `crates/terrane_core/src/art.rs`, `art_paint.rs` (`paint`) | An image texture file (not allowed) |
| Armour model | `crates/orvale_core/src/armour_model.rs` | A second armour shape |
| Model blocks (lantern and later) | `crates/terrane_core/src/model.rs`, see `memory/decisions/2026-12-07-model-blocks.md` | A special case in meshing |
| Palette and colour constants | `crates/orvale_core/src/palette.rs`, `crates/terrane_core/src/color.rs` | Duplicate RGB values |
| Pixel icon from the icon set (14 by 14, one colour, drop shadow) | `crates/orvale_core/src/glyphs.rs` `glyph(code)` drawn by `terrane_app::menu::sprite::draw_mono`; the stat's own icon is `Stat::icon()` in `stats.rs` | A second icon painter or a scaled-up smooth icon. Scale in whole points (`docs/game/ICONS_AND_TEXT.md`) |
| Number in a menu or tooltip (counts, bar values, stat amounts) | `crates/terrane_app/src/menu/look.rs` `number_font` (Jersey 10, whole-pixel size) | A random number size that blurs |
| Text colour codes (`&a`, `&l`, `&r`) in tooltip text | `crates/orvale_shell/src/chat_palette.rs` (16 colours) and `paint_tagged` in `crates/orvale_game/src/hud_tip.rs` | A hex colour typed into a tooltip |
| Recipe (any craft, grid, book, viewer) | `crates/orvale_core/src/gameplay/recipe.rs` `all()`; families in `gameplay/recipe_sets.rs` | A second recipe list the book and grid can disagree on |
| Container menu (chest, furnace, any new block menu) | `crates/orvale_core/src/containers/mod.rs` `Kind` and `Layout` | A new shift-click or slot rule per block |
| Collection reward card (unlock card) | `crates/orvale_core/src/tier_card.rs` (timeline, queue) and `crates/orvale_game/src/tier_card.rs` (drawing) | A second timing list in the drawing |
| Flat crossed pixel-art plant (cheap, two-sided) | `crates/orvale_core/src/flower_models.rs` (`meshes`), swapped in by `Library::replace` | Solid voxel heads for a plant drawn in large numbers |
| Calendar events (festivals, market, moon) | `crates/orvale_core/src/calendar.rs` | A date rule written in the menu |

## Engine, world and tests

| Need | Use | Prevents |
| --- | --- | --- |
| An arm move with wind-up, hit and recovery (swing, slash, slam, guard) | `terrane_core::moves` (`Move`, `Key`, `Ease`, `Chain`), game tables in `orvale_core::combat_moves`, played by `app/attack.rs` | A second hand-rolled swing curve like `anim::strike_curve` or `hand::strike_arc` |
| Any particle: dust, sparks, break bits, trails, sword ability effects, later enchant and spell effects | `terrane_core::particles` (`Particle` builder, `Pool`, `Burst` with `Shape`, `Cue` and `Timeline` for effects keyed to a move's share); game recipes in `orvale_core::character_fx` and `orvale_core::sword_ability`; drawn by `actor::Frame::particles` (cubes, `streak` boxes, near-camera fade) | A second particle list, pool or draw loop |
| Flames on a prop (candle wick, later torches, campfires): flicker, embers, smoke | `terrane_core::flames` (flame points by prop id, the game registers them) and `crates/terrane_app/src/flame_fx.rs` (own pool, nearest flames only) | A second per-block particle emitter or a scan of the world for burning blocks |
| Deterministic randomness | Hash of seed and world position (`crates/terrane_core/src/gen.rs`, `salt.rs`) | Generation that depends on load order |
| A speed change that must not change the world | `cargo run --release -p orvale_core --bin digest` (`crates/orvale_core/src/bin/digest.rs`) | "Faster" that quietly changes terrain |
| Biome registration | `docs/pitfalls/worldgen.md` (the four places); `crates/terrane_core/src/gencache.rs` `BIOMES` | A biome missing from the cache |
| See the 3D world at any spot, any dimension, any time (check your own terrain, placement or detail work) | `tools/snap.sh views.txt`: one line a view (`name x y z yaw° pitch°` or `name x y z at tx ty tz`, plus `h=17 d=36 wx=rain`), many views in one launch. `DIM=garden` shoots inside the Garden, `SEED=` picks the world, `VIEW=3` is fastest (about 4 s a view), default `4,2` has a horizon (about 7 s). Chunk generation is cached between runs. Header of the script says the rest. Look at the PNGs with the Read tool | A full-world headless capture (3 to 4 min a shot), asking Nathan's PC |
| Capture a screen for review | `tools/shot.sh ui <presets> [x,y,w,h]` for UI and tooltips (about 5 s), `tools/shot.sh game <presets> [chunks]` for the world; both wrap `TERRANE_CAPTURE=preset:<name>` (`crates/terrane_app/src/capture.rs`), list in `docs/REFERENCE.md`. Batch presets in one call: a first world load is about 40 s | Ad hoc screenshot code, one launch per shot |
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

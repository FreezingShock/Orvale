# Game docs (Orvale)

Design, look and rules for the game Orvale. Engine notes are in `docs/engine/`. Start at `docs/INDEX.md` for the area row.
Every file here is listed below (`tools/check_drift.sh` fails when one is missing).

## Direction

| File | What it covers |
| --- | --- |
| `GAME.md` | The game overview: name, look, systems and where each lives. |
| `PRIORITIES.md` | Order of work, dated 10 Dec 2026. |
| `VISION.md`, `ROADMAP.md`, `MOD_INSPIRATION.md` | Direction and where the game can go next. |
| `LORE.md` | The Veil and the Ore: premise, the Seven Folds, ores, Vigils, Keepers, found texts. Draft. |

## Look, menus and HUD

| File | What it covers |
| --- | --- |
| `ORVALE_LOOK.md`, `BRAND_DIRECTIONS.md` | Palette, type, controls, motion, and why. Values are in `crates/orvale_shell/src/theme.rs`; boards in `brand/boards/`. |
| `../../brand/STYLE.md` | The Oathblade brand: logo, icon, cairn, banner, their colours and rules. |
| `HEARTHBOOK.md`, `FACES_AND_BLOCK_MENUS.md` | The central game menu; Pack, Creative, chest and furnace faces. |
| `PLATE_STYLE.md`, `BUTTONS.md`, `TOASTS.md`, `BIOME_CARD.md` | The second menu style and the UI pieces built on it. |
| `TOOLTIPS_AND_ATTRIBUTES.md` | What an item tooltip shows, attribute lines and profile tiles. |
| `ICONS_AND_TEXT.md`, `GLYPH_STYLE.md` | Icons, number font, chat colour codes, how to draw a glyph. |

## Systems

| File | What it covers |
| --- | --- |
| `RECIPES.md` | The recipe table, families, the 13-cell grid, Recipe Book and viewer. |
| `ENCHANTING.md`, `REFORGES.md` | Enchants and the anvil; reforges. |
| `COMBAT_NUMBERS.md`, `BOWS.md`, `FISHING.md`, `MINING.md` | Combat maths, bows and arrows, fishing, mining and the second world. |
| `BESTIARY.md`, `COLLECTIONS_AND_CALENDAR.md` | Bestiary and Magic Find; collections and the calendar page. |
| `ATTRIBUTE_AUDIT.md` | Which attributes are wired (18 Dec 2026). |
| `BALANCE.md`, `SAVES.md` | Numbers and save rules. |

## Blocks, plants and places

| File | What it covers |
| --- | --- |
| `BLOCK_ART.md`, `FOLIAGE.md`, `TREES.md` | How blocks, plants and trees are drawn. |
| `STAIRS.md`, `STONES.md` | Stair shapes; stones, sands and walls. |
| `BEDS.md`, `BANNERS.md`, `CANDLES.md`, `FLOWER_POTS.md`, `DYES.md` | Beds and wool, banners, candles, pots, flowers and dyes. |
| `VILLAGE.md`, `VILLAGE_PALETTE.md` | The spawn village and its palette per biome. |
| `GARDEN_BRIEF.md`, `GARDEN_SITE_PLAN.md` | The Garden: brief and building sites. |

## Creatures and people

| File | What it covers |
| --- | --- |
| `CREATURES.md`, `CREATURE_PLAN.md` | Creatures as built; the next ones (proposal). |
| `VILLAGERS.md` | Villagers. |

Design docs record the decision as of their date. Check the newest decision in `memory/decisions/` before you act on one.

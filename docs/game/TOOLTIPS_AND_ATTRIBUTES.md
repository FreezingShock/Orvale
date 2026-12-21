# Item tooltips, attributes and the profile

Status: as of `main` at c7b50cf (10 Dec 2026). Facts checked by reading the code. Not seen on a GPU or a Mac.

This is what an item tooltip shows, what it does not show, and where the attribute numbers come from. Read
`ICONS_AND_TEXT.md` first for the icon, number font and colour rules this uses.

## Where the code is

| Piece | File | Job |
| --- | --- | --- |
| The tooltip, as drawn | `crates/orvale_game/src/hud_tip.rs` (`item_tip`, `draw_tip`, `header`) | Draws the game's item tooltips for the hotbar and empty gear slots. |
| The shared tooltip toolkit | `crates/terrane_app/src/menu/tooltip.rs` (`follow_pos`, header, pill, stat row) and `menu/plate.rs` | Placement, sizes and the bevelled plate. Every tooltip uses these. |
| Tooltip text (data only) | `crates/orvale_core/src/gameplay/tip.rs` | Builds the name, lines, tags and footer for a stack. No drawing. |
| Rarity | `crates/orvale_core/src/gameplay/rarity.rs` | Name colour, glow and the rarity word. |
| Stats and totals | `crates/orvale_core/src/stats.rs` | The stat registry, what each gear piece adds, the totals a player wears. |
| Attribute lines on the profile | `crates/orvale_core/src/profile_page.rs` | Each skill's attribute lines, their values and colours. |
| Profile page | `crates/orvale_game/src/menu/book/profile.rs` | Draws the skill and gear slots, the stat slots and their hover tips. |

## What the drawn tooltip shows, top to bottom

1. **Header** (`header` in `hud_tip.rs`): a square preview on the left (a bevelled frame, dark fill, rarity-shaded outline),
   the item name beside it, then the rarity pill and the kind pill side by side. A Legendary or higher rarity pill gets stars.
2. **Lines and tags:** plain text lines from `tip::Content`, drawn with `paint_tagged` so `&` colour codes work.
3. **Stats section:** one row per stat. Each row has the stat's glyph (14 pt, see `ICONS_AND_TEXT.md`), its name in its
   colour, a dotted leader, and the amount in Jersey 10.
4. **Set section** (only on a worn armour set): a rule, the set's name in the set's colour, then one row per bonus.
   The piece count comes from `stats::worn_in_set`.
5. **Frame:** the outline and inner border take the rarity colour (`rar` in `item_tip`). The plate is the shared bevelled
   plate, with sharp corners, from `menu/plate.rs`. On top of it, the rarity frame (`crates/orvale_game/src/hud_tip_frame.rs`,
   PR #918) draws corner ornaments per rarity: higher rarity gets bigger corners, a crest on the top edge from Epic, and a
   crest on the bottom edge from Legendary. The ornaments sit on the plate's 2 pt grid and skip the two cells the chamfer cuts.
6. **Optional sections** (PR #918), each shown only when the item has the data: gem sockets (one per slot, filled with the gem's
   colour), an ability (a name, a trigger tag such as RIGHT CLICK or PASSIVE, its text, an optional cooldown and cost), and a
   lore line. No item has any of this yet: a test (`section_tests` in `tip.rs`) checks that no item has sockets, an ability or
   lore. `TERRANE_TIP_DEMO=1` fills stand-in text for captures only (`hud_tip.rs`, around line 129).

**Rarity** (`rarity.rs`, from its module comment): gear climbs with its tier. Tier 1 is Common, tier 2 Rare, tier 3 Epic.
A reforge prefix adds one step, so a tier 1 piece with a prefix is Uncommon, and a tier 3 piece with a prefix is Legendary.
Materials have their own rarity in `MATERIAL_RARITY`; a material not listed is Common. A test checks every material has a row.

## What the drawn tooltip does not show

- **No click hints.** No such text is in `hud_tip.rs`, `menu/tooltip.rs` or `tip.rs`.
- **No rarity footer on the drawn tooltip.** `tip::Content` still builds a `footer` string (rarity then kind, in capitals,
  for example `UNCOMMON AXE`, tested in `tip.rs`). The drawn tooltip does not draw it, because the header pills already say
  both words (the field's comment says so). The field is kept for the tests.
- **No LEVEL line** on the attribute category tooltips (removed in #918).
- Ability, gem and lore sections exist in code now (#918), but are empty for every item. See item 6 above.

These were first recorded as missing, from a read of `main` before #918 merged. Rechecked after #918 landed on `main` (2f394e2).

## Attributes

- **Attribute lines** are per skill in `profile_page.rs`. Each line has a name, an amount per skill level, and whether it
  shows as a percent (`+12%`) or a whole number (`+4`). `value(level)` gives the amount at a level.
- **Mining's four attributes** are named in `profile_page.rs`, and `pipeline::mining_mods` reads them by name. Keep the
  names in step with that function if you rename one.
- **Stat for each attribute:** an attribute can point at a stat, so its tooltip row shows that stat's glyph and colour.
  An attribute with no stat yet shows the shared fallback icon.
- **Colours:** each attribute name has its own hue from the Orvale palette (`profile_page.rs`).
- **Source of the numbers:** the file's own header says the attribute names and per-level values are placeholders until
  Nate sets the attribute model. Do not treat the numbers as balance.

## Profile tiles

- Each stat on the profile is a slot 28 pt square (its 14 cell glyph at 2 pt a cell), centred in the slot
  (`crates/orvale_game/src/menu/book/profile.rs`, around line 607). Hovering a slot opens `stat_tip` with the stat's totals.
- Skill tiles (Combat, Mining, Foraging, Farming, Fishing) use the skill glyphs `E050` to `E054` through
  `glyphs::skill_glyph` (#918), at whole-number scale. Each tile and icon takes its skill's attribute-group colour from the
  chat palette: Combat red, Mining gold, Foraging dark green, Farming yellow, Fishing aqua. General keeps its cairn.
- Gear slots and the rest use the 12 by 12 Hearthbook sprites (`profile_page::icon(key)`).

## How to add a stat or an attribute

1. Add the stat to the registry in `stats.rs` (name, glyph code, group, a `keep` note saying why it is in).
2. Give it a glyph code from the table in `ICONS_AND_TEXT.md`, not a new painter.
3. If it is an attribute on a skill, add the line in `profile_page.rs` and point it at the stat.
4. Run `cargo test --release -p orvale_core` (the stat and profile tests) and capture the profile and a tooltip with a
   preset (`docs/REFERENCE.md` lists the presets).

## Next improvements

- Get the attribute model from Nate, then replace the placeholder numbers in `profile_page.rs`.
- Author the first gem, ability and lore data. The sections are already drawn, so an item with data shows them with no
  drawing change. Check the layout on the PC with `TERRANE_TIP_DEMO=1` first.
- Decide whether the `footer` field should go. It is only used by the tests now.
- Look at the rarity corners and crests on the PC (GPU) and the Mac. The PR says they were checked only on headless captures.
- Fix the stale header comment in `menu/tooltip.rs` (see `ICONS_AND_TEXT.md`).
- Look at the tooltip and profile on the PC and the Mac (not checked on a GPU).

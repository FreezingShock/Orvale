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
   colour, a dotted leader, and the amount in Micro 5.
4. **Set section** (only on a worn armour set): a rule, the set's name in the set's colour, then one row per bonus.
   The piece count comes from `stats::worn_in_set`.
5. **Frame:** the outline and inner border take the rarity colour (`rar` in `item_tip`). The plate is the shared bevelled
   plate, with sharp corners, from `menu/plate.rs`.

**Rarity** (`rarity.rs`, from its module comment): gear climbs with its tier. Tier 1 is Common, tier 2 Rare, tier 3 Epic.
A reforge prefix adds one step, so a tier 1 piece with a prefix is Uncommon, and a tier 3 piece with a prefix is Legendary.
Materials have their own rarity in `MATERIAL_RARITY`; a material not listed is Common. A test checks every material has a row.

## What the drawn tooltip does not show (checked, and where it differs from the brief)

- **No click hints.** No such text is in `hud_tip.rs`, `menu/tooltip.rs` or `tip.rs`.
- **No rarity footer on the drawn tooltip.** `tip::Content` still builds a `footer` string (rarity then kind, in capitals,
  for example `UNCOMMON AXE`, tested in `tip.rs`). The drawn tooltip does not draw that footer; it shows the same two words
  as header pills. Decide whether to delete the `footer` field. It is dead for drawing, but the tests use it.
- **Ability, gem and lore sections: not found.** I searched `hud_tip.rs`, `menu/tooltip.rs` and `tip.rs` for them and
  found none. The tooltip has lines, tags, a stats section and a set section, and nothing else. If Nate wants these
  sections, the data for them does not exist yet, so they need a data pass before they need a drawing pass.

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
- Skill and gear slots use the 12 by 12 Hearthbook sprites (`profile_page::icon(key)`).

## How to add a stat or an attribute

1. Add the stat to the registry in `stats.rs` (name, glyph code, group, a `keep` note saying why it is in).
2. Give it a glyph code from the table in `ICONS_AND_TEXT.md`, not a new painter.
3. If it is an attribute on a skill, add the line in `profile_page.rs` and point it at the stat.
4. Run `cargo test --release -p orvale_core` (the stat and profile tests) and capture the profile and a tooltip with a
   preset (`docs/REFERENCE.md` lists the presets).

## Next improvements

- Get the attribute model from Nate, then replace the placeholder numbers in `profile_page.rs`.
- Decide on the ability, gem and lore sections: data first, then drawing.
- Remove or keep the unused `footer` field in `tip.rs`.
- Fix the stale header comment in `menu/tooltip.rs` (see `ICONS_AND_TEXT.md`).
- Look at the tooltip and profile on the PC and the Mac (not checked on a GPU).

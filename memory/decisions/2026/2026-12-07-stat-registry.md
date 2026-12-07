# Stat registry, gear stats and profile totals

Status: Accepted for display. Numbers and the stat list are placeholders for the balance pass.

## Decision
- One registry (`crates/orvale_core/src/stats.rs`) holds the 14 stats Orvale shows: name, inline glyph, group, text and a
  "keep" reason. Tooltips, the Your Profile totals and the tests all read it.
- Every armour piece gives Defense and Health, by its set's tier (Defense 2+2t, Health 5+5t per piece, t = set tier 0 to 8).
- Tools give one stat each: Pick gives Mining Speed and Breaking Power, Shovel Mining Speed, Axe Chop Power; press tools give
  Chop Power, Mining Speed, Foraging Fortune, Fishing Speed, Strength (Fight) and Farming Fortune (Craft). Scaled by tier.
- Accessories give no stats yet.
- Totals = the body base (Health 100, Speed 100, Strength 10, Defense 0 from `buttons::Attribute`) plus every equipped piece.
- Effective Health = Health x (1 + Defense / 100), the wiki formula.
- Inline icons are Unicode glyphs in front of the name (for example `♥ +12 Health`). Code-drawn icons are not built.

## Source
Hypixel SkyBlock wiki Stats page: https://hypixelskyblock.minecraft.wiki/w/Stats (stat table, Combat, Mining, Farming,
Foraging, Fishing, Misc, Wisdom, Rift, Other). Orvale kept the stats that match one of its systems and dropped the rest,
because they need content Orvale does not have (mana and abilities, pests, sea creatures, rift, hunting, pets).
Per-stat reasons are in `REGISTRY` (`keep` field).

## Set bonuses (7 Dec, follow-up)
- Each armour set has a 2-piece and a 4-piece bonus that raises a real attribute (`stats::SET_BONUSES`). Worn sets count into `totals`.
- New attributes with their own icons: Perfect Chance, XP Gain, Perfect Yield, Regeneration.
- Tooltip: a set section with the set's colour as its header, gold "2 PIECES" and "4 PIECES" labels, and each attribute in its own colour with its icon.
- The profile TOTALS row still shows Health, Defense and EHP only. Set attributes are in `totals()`, not yet on the page.

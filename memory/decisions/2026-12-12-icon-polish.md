# Icon polish: shimmer, sparkles, pickup burst

Status: accepted (Nate's picks, 12 Dec 2026, via decision cards)

- Enchanted gear gets ONE violet shimmer colour (not per rarity), medium strength: a soft band sweeps across the icon
  every 2.6 s plus a faint breathing tint. Masked by the icon's own alpha, so light never spills onto empty corners.
- Rare and above sparkle in slots (2 stars Rare, 3 Epic, 4 Legendary and up), in the rarity colour lifted toward white.
- A stack landing in any bag or hotbar slot pops (existing scale pop) and throws a ring plus ten sparks in the item's colour.
- Derived from item data (`model::fx_wants`: enchants and rarity). Nothing is listed per item, so new items get it.
- Drawn in `hud::icon_fx` (engine side, knows no items), hooked from `model::paint_icon`, so every place an icon is
  painted shows it. Toggle: `TERRANE_ICON_FX=0` or `icon_fx::set_enabled`. Stateless maths from the clock; no per-slot state.
- Not done: held items and dropped items in the world (not cheap enough to promise), a settings-menu switch.

# Equipment tiers, stats and models (11 Dec 2026)

## Made
- 12 equipment pieces, three per slot (`gameplay/equipment.rs`): Bead Necklace, Amber Pendant, Hearthstone Amulet;
  Hearth Cloak, Wayfarer Cloak, Dusk Mantle; Twine Belt, Brass Buckle Belt, Ironbound Girdle; Bark Gloves, Delver
  Gloves, Ember Gauntlets. Each has stats, a line of lore, a recipe from sourced materials and a reforge cost.
- `stats::gear_lines` gives equipment its stats, so worn pieces add to the totals and the profile breakdown.
- Voxel models (`equipment_forge.rs`) on the talisman forge's grid: a U-hung necklace with a pendant, a pleated cloak
  with collar and clasp, a belt ring with knot or buckle, a glove with separate fingers and a cuff. Tiers add metal,
  trim and glow. `talisman_forge::Build` and its helpers are `pub(crate)` for this.
- The `hud_*` captures wear all four slots (Amber Pendant, Hearth Cloak, Twine Belt, Delver Gloves).

## Verified (and how)
- `cargo test -p orvale_core` (765 passed, with new tests for the table, the tiers and the models),
  `cargo test -p terrane_app --lib -- hud`, `cargo test -p orvale_game`, boundary guard.
- Model sheet from the game's icon baker: `/mnt/project-files/talismans/equipment_models_v1.png`.
- Headless captures `hud_pack` and `hud_book_profile` show all four slots filled with rarity frames.

## Not verified
- Not seen on the PC GPU or the Mac. The worn pieces do not show on the player figure (the dwarf model is another
  thread's).
- Stat numbers and recipes are placeholders for a playtest.

## Next
- Show worn equipment on the player figure (with the dwarf thread).
- A hover card with the full Bonuses list on the Talismans page; recipes or drops for higher talisman ranks; a source
  for the +3 talisman bag upgrade.

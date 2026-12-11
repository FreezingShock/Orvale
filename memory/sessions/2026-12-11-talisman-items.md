# Talisman items, families, models and stats (11 Dec 2026)

## Made
- `Layer::Talisman` and 70 talismans in 36 families (`gameplay/talisman.rs`): Hearth, Cairn, Fang, Geode, Delver's
  Pick, Acorn, Sheaf, Bobber, Pearl, Feather, Lucky Die, Seer's Eye, Sandglass, Seedling, Spyglass, Blade Shard, 14
  attribute Sigils and 6 skill Crests of three ranks. Each has a rarity, stats and a lore line.
- Code-generated voxel models for every family (`talisman_forge.rs`), forge-style shading, glow accents, ranks add
  detail. Sigils and Crests are tinted shared models using Nate's glyphs.
- The Talismans bag (`TalismanBag`): sorted, capacity 12, `landing` (where a dragged talisman would go), `insert`,
  `take`. `Profile.talismans`. Saved as `talisman` and `talisman_room` lines.
- Counting: `talisman::active` (bag + Pack, best of each family), `counts`, `outranked_by`, `tally`. Talisman stats
  go into `stats::totals` and the breakdown as `Source::Talisman` ("Talismans" on the profile attribute page).
  Talisman effects (the Seedling Charm's sapling) fire from carried talismans.
- Rarity comes from the talisman table (`rarity::of_gear`). Kind "TALISMAN". Recipe category by first stat.
- Eight rank-1 talismans have recipes from sourced materials; the rest have none yet.
- New worn necklace `orvale:bead_necklace` so the Necklace slot still has an item; capture profile wears it and fills
  the Talismans bag with ten talismans.
- The Hearthbook Talismans page lists the bag (fallback list); the real pouch menu is the next PR.

## Verified (and how)
- `cargo test --release -p orvale_core` (757 passed), `-p terrane_app`, `-p orvale_game`, boundary guard.
- Model sheet rendered with the game's icon baker: `/mnt/project-files/talismans/talisman_models_v1.png`.
- Headless capture `hud_book_talismans+tip1` (lavapipe) shows the bag list with counts and tooltips.

## Not verified
- Not seen on the PC GPU or the Mac. The item tooltip of a talisman in the Pack was not captured.
- Stat numbers are placeholders for a playtest.

## Next
- PR 2: the slotless Talismans pouch page (shift-click and drag in and out, sorted landing, fly-in animation, Bonuses
  list, capacity pill). Mockups: `/mnt/project-files/talismans/mock_*`.
- PR 3: Equipment in the Pack and Your Profile (equipment items with stats, shift-click equip).
- Recipes or drops for higher ranks; a bag upgrade (+3) source.

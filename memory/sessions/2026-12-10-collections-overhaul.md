# Collections overhaul (10 Dec 2026)

## Made
- Every Collections material is a real item with its own icon (`hub::collections`, `SKILL_ITEMS` + `MINING_ITEMS`); non-gatherable lumps (sticks, buckets, ingots) left the list. Combat and General have no gatherable items yet, so they are empty.
- Each material has a subpage (`BookPage::Material`, preset `hud_book_material_<item>`): five milestone slots in one row. Grid tooltips show the item icon, "MILESTONE N", the gold bar from the shared helper (#935, `hud_tip_bar.rs`) and a yellow "Click to view!" footer.
- Words: "milestone" replaces "tier" in the UI. Milestone 1 gives +5 Health, milestone 3 +1 Intelligence, every milestone +5 Hearth XP (dark gray "+", aqua amount, chat codes 8 and b). Skill ladders add stats and armour recipes (`collection::rewards_at`).
- Hearth Level now counts 5 XP per milestone (`HEARTH_XP_PER_MILESTONE`). A rewards page under each milestone is left for later: the slot shows "Click to view!" and the click does nothing.
- Script `docs/workflow/input-scripts/collections_milestones.input`.

## Verified (and how)
- `cargo test -p orvale_core --lib` 744 pass; `cargo test -p orvale_game --lib book` 14 pass.
- Headless lavapipe captures and the input script (4 checks pass); shots in /mnt/project-files/collections/.

## Not verified
- Real GPU and Mac. The bar showed 0 / 40 in the capture (count-up not finished on a slow software frame).
- Health, Intelligence, chop/crop/catch stats are shown and counted but not applied to the player; only Mining stats apply.
- Foraging, Farming and Fishing counts only rise for items the game drops today (log, sap, sapling, seeds); wool, honeycomb, pearl have no source yet.

## Next
- Rewards page per milestone; apply the new stats; Combat items once mobs drop things.

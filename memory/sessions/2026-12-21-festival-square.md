# Festival square (21 Dec 2026)

## Made
- `garden_layout/festival.rs`: round flagged plaza, maypole with hay sheaves, thatched stage (steps, back drop, ridge beam, hanging lanterns, undersides), four corner poles with fence lantern strings, two harvest tables with hay-bale benches. Site (6,139) r 14, `Kind::Festival` in buildings.rs (own constants X/Z/R so the site plan can move it).
- Door path from the existing connector code joins the avenue at z 154 (checked by column scan).
- Harvest Festival = last day of autumn (already in `calendar.rs`): `is_harvest_festival`, farming XP doubled in `farming_xp` (character.rs), blurb mentions it.

## Verified
- `cargo test --release -p orvale_core` all pass (garden audits, new festival and calendar tests); `cargo check` terrane_app.
- Headless captures (software Vulkan): /mnt/project-files/festival-square/.

## Not verified
- Real GPU look; live play of the double XP on the festival day; the site plan thread may move the square.
- No NPC crowd or music yet.

## Next
- Villagers gather at the square on the festival day; stalls and bunting; move to the site given by GARDEN_SITE_PLAN.md.

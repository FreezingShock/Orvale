# 21 Dec 2026: building facing as one line

## Made
- A site's facing is the last argument of its `site_f(...)` line in `garden_layout/buildings.rs`. Study and Weaver now turn too (floor, blocks, beds, doors via `cell_for` / `ground_for`), as Fletcher, Cookhouse, Grower home, barns, mills and sheds already did.
- Old Fennick's post and home and Maren's post and home use `world_col` / `world_step`, so villagers follow the turn.
- Test `garden_layout::rotate::tests::every_site_turns_all_four_ways`: every house with a home, turned all four ways, keeps its door open and its job block and bed reachable on foot from the door.

## Verified
- `cargo test -p orvale_core`: 1457 passed.

## Not verified
- Not seen running. Study and weaver are still South; the yard walk (`study::walk`) and plaza paths stay in world coordinates, so a turned study needs its walk moved by the site-planner thread.
- Weaver's idle yaw is still fixed.

## Next
- Site-planner thread picks real facings; add the walk turn for the study when it does.

# Carrot and potato crops (2026-12-17)
Status: done, awaiting Nate's eye on the look.
## Made
- `crops::Crop::Carrot` and `Crop::Potato`: eight stage blocks each (`blocks::ROOT_CROP_DEFS`, last of all), sown with the root
  itself (`seeds() == item()`, no seeds drop), same growth, water and fertilizer rules as the cereals. `Crop::bale()` is now an
  `Option` (root crops have none).
- Drops (`crops::ROOT_DROPS`, `harvest_crop`): a growing root crop gives back its one root; ripe gives 2 to 4 (avg 2.9).
  Farming Fortune repeats the set as for wheat.
- Models in `root_models.rs` from Nate's references (17 Dec): three carrots per cell in a loose triangle with orange shoulders
  that grow each stage and leafy pads on the blades; one potato vine in the middle with round leaves, tubers pushing up from
  stage 2, buds at 5, lilac flowers at 6, a turning vine and plump tubers when ripe. About one block tall ripe.
- Items `orvale:carrot`, `orvale:potato` with forged icons (`item_forge::carrot`, `potato`), collections, creative food list,
  Hearthbook farming category and sources. Farm lab rows (carrots z = -3, potatoes z = 7) and views
  `farm_lab_carrot_stages`, `farm_lab_potato_stages`.
- Round 2 (Nate, 19:00 UTC: low potato stages looked odd, vines didn't meet the tubers): each potato stem keeps its own
  direction and its own tuber at every stage, joined by a pale runner, and every stage is the last one bigger; flowers kept.
## Verified
- `cargo test -p orvale_core --lib`: 1264 pass (new tests: drops, root shows more each stage, potato flowers, plants on their spots,
  every stage taller and fuller, vertex budget).
- Headless captures (Xvfb + lavapipe, seed default, h=15): /mnt/project-files/carrot-potato/.
## Not verified
- Real GPU. Ripe carrot is the heaviest crop sprite (about 7600 vertices against wheat's 4500, cap 8000); a ripe carrot field
  costs more than a wheat field. Not benched on the PC.
- Planting by right-click and the drop counts were not played; they go through the same code path as barley seeds.
## Next
- Cooking: baked potato, carrot dishes as foods (`food.rs`). Villager trades and village farm rows for the root crops.

# 2026-12-14 Split wheat crop and wheat item

## Made
- Crop block renamed `wheat_crop` (ripe stage; hidden from creative like the growth stages). New material `orvale:wheat` ("Wheat", Food), every recipe/trinket cost that used the `wheat` block key now uses it.
- New sheaf model `item_forge::wheat_sheaf` (tied bundle) is the icon and held model of the item.
- Ripe crop drops Wheat (Farming Fortune applies) plus 1-3 seeds; growing stages drop 1 seed and no wheat.
- Sheep lure, collection, recipe hint, rarity row, catalog SHARED entry follow the new key.

## Verified
- `cargo test -p orvale_core` passes (1098), boundaries test passes; Linux release build; Xvfb capture `hud_icons_drops` shows the sheaf (software renderer).

## Not verified
- GPU look, held-in-hand view, old saves holding the `wheat` block key (saves may break per Nate).

## Next
- Nate's eye on the sheaf icon and held model.

## Update: per-stage drop table
`crops::STAGE_DROPS` (wheat, wheat-extra chance, seeds, seeds-extra chance): stage 0-2 seeds only; 3 stalk 15% wheat; 4 joint 30%; 5 boot 55%; 6 flower 1 wheat (+50%); 7 ripe 2 wheat (+50%) and 1 seed (+50%). Farming Fortune repeats the whole set (both wheat and seeds). Test covers table and Fortune.
Rolls are fresh per break (loot::salted with a per-break nonce), not fixed by cell.

# Bone meal and bone blocks (14 Dec 2026)

## Made
- `orvale:bone_meal` (item, code-made pale heap model) and `bone_block` (cube, last block id after the carpets; ring ends, ridged sides, `block_art`).
- Recipes: 9 bone meal -> 1 bone block; 1 bone block -> 9 bone meal. Bone meal sits in the Farming recipe category.
- Use: right-click with bone meal. On a crop it moves it on like fertilizer (1-3 stages). On grass it raises up to 6 wild flowers within 2 blocks (one flower leans the patch; 15 flowers possible). New `UseKind::BoneMeal` in worker.rs, `farming::bloom`, `farming::blooms_on`.
- Tests: bloom is deterministic; worker test for crop path, grass path, stone refused; block table counts.

## Verified
- `cargo test --release -p orvale_core` (1006 pass), `-p terrane_core` (357 pass), worker test `bone_meal_moves_a_crop_and_raises_flowers_on_grass_only`.
- Headless gallery capture (lavapipe): /mnt/project-files/bone-meal/bone_block_gallery.png, bone block reads as bone.

## Not verified
- Not seen on a real GPU. The bone meal item icon and flower patch in game were not seen (headless only had the gallery).
- Bone meal pouch/heap model look unchecked.

## Next
- Add the recipe 1 `orvale:bone` -> 3 bone meal (marked TODO(bone) in gameplay/data.rs) once the bestiary PR puts `orvale:bone` on main, plus the Collections/rarity/source rows for bone there. Until then bone meal is creative-only.
- Compost bin (rotten flesh to bone meal) is Nate's list item 8, not built.

## Update
- Bone recipe added after `orvale:bone` landed (#1305): 1 bone -> 3 bone meal. Bone meal is now survival-obtainable.

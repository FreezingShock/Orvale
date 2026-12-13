# 2026-12-13 Sounds for the 13 Dec features

## Made
- Ui (via `Event::` of the same name): BannerPaint, BannerClear, BoneMeal, Sprout, BookBind, Fletch, LuckyFind.
- Creature: SpearJab `spear_jab`, SpearHit `spear_hit`.
- `Matter::Reed`: blocks named *cane* or *reed* (sugarcane) get a hollow snap on place/hit/break; legs through them
  play `Sound::Reeds` (`body_reeds`) instead of Brush. Automatic by block name, no wiring.
- Banners sound like cloth (`is_cloth` matches "banner"). Automatic.
- Already existed: fox voices (FoxCall/Hurt/Death), XP and Hearth level-up toasts (XpLevelUp, LevelUp).
- Listening file: /mnt/project-files/sound-overhaul/features-13dec/listen_all.wav with listen_all_cues.txt.

## Verified (and how)
- `cargo test --release -p orvale_core`: 1011 passed. App and game check clean. Cache 46.1 MB, loudest peak 0.88.

## Not verified
- Not heard. Ui and Creature sounds play only once their owners call them.

## Next
- Owners wire: banner designer (paint, clear), spear (jab, hit), bone meal use (BoneMeal, then Sprout on growth),
  enchanting book bind, fletching, LUCKY FIND toast.

## Wiring (same PR; owners' threads were finished)
- Spear: `attack_press` plays SpearJab (own_sound) when a spear move starts; a melee hit with a spear plays SpearHit
  at the creature (frame.rs creature melee).
- Bone meal / fertilizer: on the world's Used reply, BoneMeal then Sprout (field borrows: `gpu` holds `self` there).
- Enchanting table: Book mode plays BookBind instead of EnchantApply.
- Crafting: `sound::craft_event(recipe)` gives Fletch for any arrow recipe (`bow::arrow_def`), SlotClick otherwise;
  used by the Pack grid and the Workbench page. terrane_app 386 and orvale_core 1012 tests pass.

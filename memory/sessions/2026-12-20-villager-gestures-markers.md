# Villager gestures, chats and quest markers (20 Dec 2026)

## Made
- `villagers::anim`: eight new idle gestures. Trade gestures chosen with `Gesture::of_job` (Grower CheckCrop, Cook and
  Smokehand Restock, smiths/Weaver/Fletcher Inspect, Carpenter/Mason Measure, Lorekeeper/Wayfinder Peruse, Hearthseer Palm;
  Angler and Wanderer keep the common set) and `Chat`/`Listen`, the two halves of a talk (`CHAT_TIME` 9 s, they swap the
  floor on the same clock). `sim::pick_gesture`: half the time the trade's own. Cadence is unchanged (still rare).
- `sim::pair_chats`: two idle neighbours 1.4 to 3.5 blocks apart, nobody watching, chat with a 0.0004 chance a tick
  (about once in three minutes for a pair that stays close); each faces the other (`Villager::chat`); the player coming
  close ends it. Head-follow as you pass was already there (`GLANCE_RANGE` 9), left as is.
- Quest markers: `crowd::Mark`, drawn by `bubbles_ui` above the name plate (a marker alone from 26 blocks). Gold Quests
  glyph = work on offer, light purple = the story villager has more to tell, green check on a pulsing ring = bag holds
  enough to hand in (`frame::villager_marks`, hidden while a talk box or the Pack is open).
- Quest crop highlight: `CropQuest::tint` (wheat gold, barley lime, corn orange) and `CropQuest::highlight`;
  `Villagers::quest_highlights` (taken quests, also while their giver is unloaded); `orvale_core::highlight::set_quest` /
  `combined` keep these apart from `/highlight`; `App::sync_quest_highlights` hands the renderer a list only on change.
- Capture: preset `villagers_gestures`; the staged villager row now stands six blocks ahead of the camera (same spot for
  the old presets), so it can be shot in any dimension.

## Verified (and how)
- `cargo test --release -p orvale_core --lib -- villagers highlight`: 55 pass (new: chat pairing, job gestures, quest
  colours, quest highlight list). Game built `-p orvale_game --locked` on Linux.
- Headless lavapipe: /mnt/project-files/villager-gestures/ (staged row with plates and all three markers; the three quest
  colours on ripe crops in the farm lab via `+hl=`).

## Not verified
- The quest wiring itself (taking a quest in the Garden, markers following the state, highlight turning on) was not run
  headless: Garden posts do not populate there. Markers in the picture come from the staged row. Needs a PC run in the Garden.
- Gestures seen as still frames only; chats between real villagers never seen. No GPU or Mac run. No perf bench (one
  extra pass over nine villagers a tick).

## Next
- PC check: take the wheat quest, see the gold marker turn into the green check after picking 32 wheat, ripe wheat lit gold.
- The quest-save and familiarity threads own persistence of `quest_taken`; the highlight reads it from `Villagers`.

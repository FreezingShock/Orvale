# Sound gaps: hares, deer, doors, trapdoors, litter, petals, menu clicks (13 Dec 2026)

## Made
- Creature voices: `HareCall/Hurt/Death` (thin, high; the call is heard only about 1 time in 4) and `DeerCall/Hurt/Death` (low breathy grunt, snort-bark, sinking groan). Deer and hares no longer reuse the sheep.
- `Ui` sounds: `DoorOpen/DoorClose`, `TrapOpen/TrapClose` (played where the door is, from `Msg::Swung` and a new `Msg::Flap`), `BottleShatter` (replaces the orb chime when an XP bottle breaks), `ButtonClick`.
- Footsteps: `Sound::Litter` (maple leaf litter, crisp) and `Sound::Petals` (cherry petals, a faint hush) replace `Brush` as the plant layer on those blocks.
- Menu feel: `terrane_ui::Ui::take_feel()` reports a click on any clickable egui widget, and a move onto a wide button or row (square slots do not tick). The app plays `ButtonClick` / `ButtonHover` only if the frame's own cue list is empty, so slots, pages and menu opens keep their sounds and nothing doubles.
- Already there (no change): bow draw, full draw, shoot, arrow hit and thud, arrow pickup; XP orb and level; waterfalls scale by height (`falls_level`, `Splash { force }`).
- Demo: /mnt/project-files/sound-gaps/new_sounds_demo.wav (+ timeline txt).

## Verified
- `cargo test -p orvale_core sound` passes; `cargo check -p terrane_app` builds; sound_preview renders every new clip, peaks 0.04 to 0.36.

## Not verified
- Nobody has heard them in game; the menu click and hover were not run (no GPU/window here). Door open/close is by parity per door (a placed door counts as shut), so a world-generated open door will play the wrong one once.
- Signs have no sound beyond their wood placing sound: text editing does not exist yet.

## Next
- Listen, then tune levels: hare trims in `creatures::level_trim`, hover tick, door open (quietest).
- A sign text-edit tick when sign text lands. Real open/closed door state if it is ever stored.

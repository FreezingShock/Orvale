# W08: Sounds: chimes, pickup, craft

Wave 2. Goal: the game makes a sound for the moments that matter, and a missing audio device does not crash it.

## Owns
- `crates/orvale/src/sound/*`

## Read first
`docs/game/GAME.md` (sound), `docs/game/SAVES.md` (no), the "Name sounds" PR #314 for the `Sound` keys.

## Steps
1. Add these keys to the `Sound` enum with a name and a file (the existing sound assets; do not add new audio files in this
   PR unless Nate asks): `button_press`, `tier_up` (used by W02), `pickup`, `craft_done`, `break_block`.
2. Map each key to a sound in the table. Keep the table in one file.
3. Check `Audio::open()` failing: the game must keep running with no sound. Add a test that calls the play function with no
   device and does not panic.
4. Volume goes through the settings value that already exists. Do not add a new setting.
5. Rate-limit: one sound per key per 80 ms, so a fast break does not make a buzz. Test the limit with a fake clock.

## Tests
- `cargo test --release -p orvale sound`

## Capture
None. CI does not hear sound. The check is a listen on the PC: `pickup`, `craft_done`, `button_press`, `tier_up`. The
coordinator sets up the listen; Nate or the PC owner confirms.

## Done when
Every key has a sound, the no-device test passes, and the listen check is written in the session log as "not heard yet"
until someone does it.

## Not in scope
Ambient village sound (W10). Music.

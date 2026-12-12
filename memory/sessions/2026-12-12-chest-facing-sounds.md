# 2026-12-12 Chest facing and container sounds (follow-up to #1146)

## Made
- Chest states for four facings (shut and open, eight blocks); a placed chest faces the placer; the lid turns with it; the busy swap keeps the facing (`Cmd::SetBlock { cell, busy }`, `Kind::busy_block`).
- Sounds in `sound/ui.rs` and `events.rs`: `ChestOpen`, `ChestClose` (played when the lid lifts and lands) and `FurnaceCrackle` (a World-category sound, played from the nearest lit furnace within 14 blocks, panned and faded by distance). `sound/ambient.rs` untouched.
- Script `chest_lid_east.input` (placed from the west).

## Verified (how)
- orvale_core and terrane_core tests pass (sound catalogue, block table, loot drops, facing round trip).
- Headless run: chest placed looking east faces the player, the lid hinges at the back and eases shut (filmstrip in /mnt/project-files/chests-furnaces/models/).

## Not verified
- Nobody heard the sounds: headless runs have no audio device. Levels and the crackle rhythm need ears on a PC or Mac.
- Real GPU, Mac, Windows. Furnaces have no facing (mouth on every side, by design).

## Next
- Listen to the three sounds and tune; a furnace with a single front mouth would need facing states and a directional art pattern.

## Follow-up (same day, PC check): lid reveal and script
- A chest opened from a closed Pack now waits 0.3 s (`hud::CHEST_PEEK`, `Hud::chest_peek`) so the lid is seen lifting before the glass rises. Furnaces and stations open at once.
- `expect count_min <item> <n>` added to scripted input; the furnace script expects at least 1 ingot (the PC smelts 3).
- Verified headless: open filmstrip shows the lid up before the panel (chest_lid_open_filmstrip.png). Not verified: how the 0.3 s feels in real play.

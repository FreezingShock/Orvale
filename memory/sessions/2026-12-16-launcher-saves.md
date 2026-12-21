# Launcher shows worlds and characters (16 Dec 2026)
## Made
- Launcher "Your saves" card with two tabs. Worlds: world glyph in ember (same hash as the game's list), name, size, seed, playtime, last played, Hearth Level + fill. Characters: race glyph in its skill colour, name, race, Hearth Level, seven skill levels.
- `orvale_launcher/src/worlds.rs` reads `saves/worlds.txt` (8- or 9-column) and each world's `player.sav` (`race`, `character`, new `peek` line). Old `seed_<n>` folders still listed.
- Save writer adds one `peek <7 skill levels> <hearth> <fill permille>` line (older builds skip it). The launcher cannot compute levels (orvale_core), so the game writes them.
- Capture hook ORVALE_LAUNCHER_TAB=characters.
## Verified
- Builds; save tests pass (70). Screenshots under Xvfb in /mnt/project-files/launcher-saves/.
## Not verified
- Real GPU/Windows/Mac; saves written before this build show level 1 until played. Playtime column needs #1469.
## Next
- When per-character files land, change `worlds::load` to read them (only place that derives characters from world saves).

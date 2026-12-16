# Saved worlds and the world list (15 Dec 2026)

## Made
- `orvale_core::save::worlds`: a world has an id, name, seed, size, favourite and last-played time in `saves/worlds.txt`; its
  folder is `saves/world_<id>`. Old `seed_<n>` folders are adopted as "World <n>". `store::world_dir` asks the active world first, so
  two worlds can share a seed. `worker.rs` and `app/sky.rs` now go through `world_dir` too.
- Title Play opens the world list (`menu/worlds.rs`): rows with a star (animated pop), a play button, double click to play, Back and
  New. New World: name, seed (dice), size chips (Small/Medium/Large = 10,000/20,000/30,000), Back and Create; room kept for later options.
- New glyphs: Star (outline and filled), Plus, World, Back (`menu/icons.rs`).
- `Act::OpenWorld(id)`: the window saves the open world, switches seed and folder, then calls `Game::world_chosen` (character select).
- `Menu::close` clears the stale glass panels, so the character select no longer sits on a ghost of the closed page.
- Nate chose "size is a label": terrain stays endless; size is saved and shown only.

- Round 2 (Nate, 15 Dec): each world counts playtime (flushed on every save, menus and pauses not counted) and shows it in the row
  subtitle; each row wears a stable pseudo-random attribute or skill glyph (E000 to E054) in one ember colour at 2 pt a cell;
  placeholders "World Name" and "Seed (Blank is Random)"; a hairline after the SIZE label fades out to the right.

## Verified (and how)
- `cargo test -p orvale_core save::` (69 pass, includes 5 new worlds tests), `-p orvale_game` (38 pass), boundary guard passes.
- Headless captures `preset:worlds`, `preset:new_world` (lavapipe) and script `worlds_create_flow.input`: Play, New, Create ends on the
  character select. Shots in /mnt/project-files/world-select/.

## Not verified
- Anything on a real GPU or on Mac; the double click and star click by hand; the real animation feel (stills only).
- Typing a name (scripts cannot type into menus). Switching worlds while a world is open (only the title path was run).
- Windows build (CI will say).

## Next
- Scripts that click Play still go straight in (`TERRANE_PLAY_WORLDS=1` turns the list on for a script).
- The character thread extracts the Profile from `player.sav` after this merges.
- Rename, delete and copy of a world; sort options; a real world border if Nate wants one; difficulty and the last option.

## Round 3: playtime lost through Back to Title (PC stress test, 16 Dec)
- Cause: the play clock was dropped whenever a menu was open at save time. Now `track_playtime` (every loop) adds the time up to the
  moment a menu opens, and `add_playtime` also sets last played. Verified: unit test only. Not seen: the PC repro (Esc, Back to Title).

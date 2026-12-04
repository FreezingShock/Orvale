# 2026-12-04: the player is saved per world, in a versioned text file

Status: Decided (Nate asked for "saving to a high degree with good data storing", 4 Dec 2026).

## Decision
- The player (bag, hotbar, equipment, progress, mode, pose, crafting grid) is saved per world in
  `saves/seed_<n>/player.sav`, next to the world's block edits and clock. The launcher's "Your worlds" panel lists the
  same folders. A new world starts a new player; before, the bag carried over between worlds.
- Format: plain text, version in the first line, CRC-32 over the rest, stable string keys for items, materials,
  stats, prefixes and actions. Unknown lines are skipped; a missing line takes its default. See `docs/game/SAVES.md`.
- Writes are atomic (temp file, then rename), keep one backup of the last good save, and never overwrite a damaged
  file or a file from a newer version. A damaged save is set aside, not deleted.
- Saved when the player leaves a world (Back to Title, Quit, closing the window, changing seed) and every 30 seconds.
  Capture runs never read or write a save.
- Block-edit region files: a region that exists but cannot be read is not rewritten (it used to be replaced by
  the session's edits alone). Its edits are merged back when it reads again.

## Why
- Everything the player owns was lost on quit. Item ids are strings so a new item cannot shift an old save.
- Text rather than binary: a person can read a save when something goes wrong, and a new line costs nothing.

## Not decided yet
- Items lying on the ground are not saved.
- Save failures from the world thread (block edits) are only printed; the toast covers the player save only.
- `terrane_app/src/app/mod.rs` now holds the save glue (about 110 lines at the end). It is a file already on the
  known-breaks list. A separate file was rejected by `boundaries.rs`, which allows no new engine file to name the game.

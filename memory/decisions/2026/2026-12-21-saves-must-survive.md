# Saves must survive one bad file

Status: Decided (Nathan asked for save and load robustness, 21 Dec 2026). Replaces the 8 Dec rule that saves may be
broken without migrations. Old test worlds need no rescuing.

## Decision
- Player saves change format only through `VERSION` and a step in `MIGRATIONS` (`docs/game/SAVES.md`).
- A new region format takes the next `TRN<n>` magic and keeps reading the one before it.
- Small save files go through `store::write_atomic` (keeps `.bak`) and `store::read_backed` (recovers, and tells the
  player). Region files keep a `.bak` per session.
- Nothing written by a newer version is overwritten.

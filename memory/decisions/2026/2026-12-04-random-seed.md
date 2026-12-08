# 2026-12-04: a new install opens a random world, and Orvale remembers the last one

Status: Decided

## Decision
- Random seeds run from 0 to 10000 inclusive (`seed::RANDOM_MAX`), set by Nathan on 4 Dec. Every random pick goes through `seed::random()`: a new install, F6, a blank seed in the pause menu, and the Change Seed random option.
- With no seed typed on the command line, Orvale opens the last world played. The pointer is `saves/last_world.txt`,
  one decimal seed. Each world's chunks stay in `saves/seed_<n>/`, so the seed is already in the save folder's name.
- A folder `saves/seed_7` with no pointer file counts as the last world (so an old save still opens).
- Otherwise (no pointer, no `seed_7`), the first launch picks a random seed with `seed::random()`.
- Every seed change remembers the new world: the F6 random world, a typed seed from the pause menu, and a command-line seed.
- Capture mode (`TERRANE_CAPTURE` set, no seed on the command line) still opens seed 7, and never writes the pointer, so
  capture presets cannot change the player's last world. Tests and benches pass their seeds explicitly.

## Why
- Nathan asked why it was always seed 7. Each launch with a random seed would otherwise open a different world and lose
  the one the player was in, so the pointer is what keeps the same world across launches.

## How to apply
- Do not default a non-capture launch to a fixed seed again. Use `seed::launch()` and `seed::remember()`.
- Keep capture presets on seed 7 (`docs/REFERENCE.md`), and keep the pointer write out of capture mode.

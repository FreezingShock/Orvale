# Sound volume: Master, Music, World and UI

Status: accepted (thread request from Nate, 7 Dec 2026). Code in PR for branch claude/project-thread-vzwn3w.

- Options has four levels: Master, Music, World and UI. World is the old "effects" slider (blocks, footsteps, landings).
  UI covers buttons, the Pack, the Hearthbook, slots, chat, commands and levels.
- Every sound belongs to a category (`sound::Category`). Settings file keys stay `effects_volume` (World) and `ui_volume`.
- Interface sounds come from one event table (`sound::events`). Add a sound for a game event there.
- Sounds stay procedural (no audio files). Clips are cached in variants; pitch and level vary per play.
- Perf toggle: `sound_prewarm` in the settings file (on by default). Off means clips are made on first use.

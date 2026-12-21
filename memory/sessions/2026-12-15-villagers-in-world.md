# Villagers in the world (15 Dec 2026)

## Made
- `orvale_core::villagers::{sim, anim, path, sites}`: nine villagers per village, A* paths, wandering, ten idle
  gestures, glance and wave at the player, flee from hostiles, claims (Wanderers take free job blocks with a puff and
  a change-of-clothes spin; a broken block reverts them), per-trade work motions.
- Engine hook `PlantContent::chunk_built` (default no-op) so the game can note job blocks per built chunk.
- App glue in `app/frame.rs` (villagers_frame, draw_villagers); presets villagers_row/acts/faces.

## Verified (and how)
- `cargo test -p orvale_core` villagers tests (paths, wander, flee, wave, claims and loss); boundary guard passes.
- Headless lavapipe captures of the three presets (/mnt/project-files/villagers/in-game-v1/).
- Cost: 1.7 us per frame for nine villagers (release, flat world).

## Not verified
- Live walking, claims and puffs never seen at real frame rate or on a GPU. Doors and beds not used yet.

## Next
- Night: go indoors, open doors, sleep in beds (claim a bed like a job block). Talk panel, bubbles, voice lines.

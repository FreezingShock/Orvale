# 2026-12-17 Preload the full view during the character select

## Made
- `Cmd::Preload` now carries the game's view (chunks, detail levels) and the worker streams that whole view round the
  player's spawn while a scene (the character select) is up, not only the finest ring. `TERRANE_PRELOAD=0` is still the off switch.
- Scripted input `docs/workflow/input-scripts/character_select_stream.input`: title Play, world list New and Create
  (needs `TERRANE_PLAY_WORLDS=1`), select New, name, Create, 15 s on the carousel, Play, a high view, a far teleport and back.
  Button centres at 1280x720: select New (734, 656), name field (640, 576), Create (734, 656), Play with one character (640, 656).
  `key tap Enter` does not reach the name field; click instead. F6 is a new random seed, not a rebuild.
- Stream check scenario `teleport_back` (`TERRANE_STREAM_CHECK=teleport_back`): jump away, settle, jump back.

## Verified (and how)
- `cargo check` and `cargo test -p terrane_app` (395 pass) on Linux; CI green on #1524.
- PC (RTX 3060 Ti), scripted flow, one run each, different seeds: queue at Play 10,873 (main) vs 2,227 (branch); at the 11 s
  shot about 6,700 vs 0; no hole lines, stale 0 in both; fps similar (91/97 vs 88/152).
- Headless stream check `teleport_back` (seed 7, view 12x5): both jumps clear (holes and lag reach 0 in about 38 s), so the
  pure teleport-and-back streaming logic does not leave coarse ground.

## Not verified
- That the "coarse LODs never refine after Play" report is fixed. It was not reproduced at ground level on main: the PC
  high-view comparison (y 130) is confounded, because the finest ring is two chunks tall and ground 70 blocks down is level 1 by design.
- Memory and CPU during the select (the world now streams its full view while the select is up, about 13,000 chunks); not benched on the 8 GB Mac.
- The stair at seed 9347 that unloaded its chunk: not reproduced.

## Next
- A ground-level before/after on the PC: after Play, `wait_settled`, then a shot at the player's feet and a short walk, on a fixed seed.
- Bench select-time memory on the Mac; if too high, cap the preload view while a scene is up.
- Reproduce the stair edit with a scripted placement (see the shot in the thread: ground flat, props floating).

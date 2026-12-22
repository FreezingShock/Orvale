# 2026-12-22 letting go of the old world gently

## Found (PC logs portal_pc_G1, G2: main with #1903)
- 32 of the 33 slow frames with their spans in the logs (50 to 110 ms, screenshot readbacks left out) come between
  arriving in the Garden and the next `preload home`. One follows an arrival at home.
- Every span stretches at once (chat, uniforms, ui, pump), so the main thread is held up, not busy.
- The Garden building faster (#1903) halved the longest settle (11.3 to 4.6 s) and did not move these frames.
- What differs between the two arrivals: going in throws away the whole home world (chunks, generator caches, GPU
  pages) at once; coming home throws away the small Garden.

## Made
- `retire.rs`: a left world closes its files on the world thread, then a thread of its own frees the chunks 512 KB at a
  time with 2 ms between. `TERRANE_RETIRE=now` is the old way; `keep` never frees (a bench only: it leaks).
- The old GPU pages wait 300 ms (so no page is still in use by a frame), then go one each 15 ms.
  `TERRANE_RETIRE_GPU=now` is the old way.
- `World::close` and `Closed::free` in terrane_core.

## Verified
- terrane_core and terrane_app tests, clippy on terrane_core; `portal_home.input` passes on the cloud box in all three
  modes, and the log shows chunks and pages freed in steps.

## Not verified
- That this removes any slow frame: the cloud box draws in software and cannot show it. PC matrix of the toggles next.

## Next
- `keep` with slow frames still there means freeing chunks is not the cause; then the limit gets written down.
- The generator's caches still go in one piece at the end (`gen.rs` was in another open PR).

## Lessons
- none: the cause is not proven yet; the PC matrix decides what to write down.

# 2026-12-10 Chunk reveal audit: scripted streaming checks

## Made
- Script commands `wait_settled <ms>` (asks the world thread to sync, then waits for every reveal to end; reports the time or why it failed) and `expect holes <max>` (worker counts chunks dropped while wanted ground was left undrawn).
- `docs/workflow/input-scripts/stream_checks.input`: load, fly up and down, teleport near, far and home, walk; PASS/FAIL on each.
- Two reveals audited by reading: the pool reveal (`Pool::advance`, gate, front glow) and the LOD dither crossfade (`lod::keep`, `staged`, `drawn_under`).

## Verified (and how)
- Headless Linux software render (3 fps, 4 cores): holes stayed 0 through fly up, fly down, three teleports and a walk. `cargo test -p terrane_app script_input` passes.
- A first version of `wait_settled` trusted the world thread's periodic stats and passed falsely after a far teleport (a pass can block for seconds on a mesh batch). Now it sends `Cmd::Sync`.

## Not verified
- No GPU run. Load time after a teleport on the PC, and whether the reveal looks right, are unseen.
- One run ended with 4 chunks hidden after a teleport home while a far teleport was still loading; two reruns did not reproduce it.
- No behaviour fix yet: nothing was found that reproduces on the software box.

## Next
- PC run of stream_checks with TERRANE_STREAM_LOG=1 at view distances 8, 12, 16 and quality Low, Medium, High; read the wait_settled times.

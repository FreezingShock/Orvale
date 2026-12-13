# 2026-12-10 Chunk reveal audit: scripted streaming checks

## Made
- Script commands `wait_settled <ms>` (asks the world thread to sync, then waits for every reveal to end; reports the time or why it failed) and `expect holes <max>` (worker counts chunks dropped while wanted ground was left undrawn).
- `docs/workflow/input-scripts/stream_checks.input`: load, fly up and down, teleport near, far and home, walk; PASS/FAIL on each.
- Two reveals audited by reading: the pool reveal (`Pool::advance`, gate, front glow) and the LOD dither crossfade (`lod::keep`, `staged`, `drawn_under`).

## Replay fix (after Nate: "the animation replays multiple times, chunks keep floating down, then randomly unload, dither bands")
- Cause found by reading and measured: `Pool::on_screen` looked for shown finer chunks only in the middle 2x2x2 cells of a coarse chunk, and air or buried chunks are never in the pool, so level 2+ chunks often missed ground already drawn. They then revealed again, and the worker dropped the finer chunks under them while they were hidden (the unloads, the dither band).
- Second cause: in the crossfade band a fine and a coarse chunk cover the same ground and both revealed (headless load: 662 reveals over drawn ground, 0 after).
- Fix: `shown_index.rs` (counts of drawn finer chunks per coarser cell, exact), and a reveal that comes due over drawn ground is skipped (`TERRANE_REPLAY_SKIP=off` restores the old behaviour for A/B). New checks `expect replays <max>` and `wait_near <ms>`.

## Verified (and how)
- Headless Linux software render (3 fps, 4 cores): holes stayed 0 through fly up, fly down, three teleports and a walk. `cargo test -p terrane_app script_input` passes.
- A first version of `wait_settled` trusted the world thread's periodic stats and passed falsely after a far teleport (a pass can block for seconds on a mesh batch). Now it sends `Cmd::Sync`.

## Not verified
- No GPU run. Load time after a teleport on the PC, and whether the reveal looks right, are unseen.
- One run ended with 4 chunks hidden after a teleport home while a far teleport was still loading; two reruns did not reproduce it.
- No behaviour fix yet: nothing was found that reproduces on the software box.

## Next
- PC run of stream_checks with TERRANE_STREAM_LOG=1 at view distances 8, 12, 16 and quality Low, Medium, High; read the wait_settled times.

## Addendum: teleport fill
- `lod::teleport_order` (near ground, then coarse to fine) is the default after a teleport; `TERRANE_TELEPORT_FILL=urgency` restores the old order. PC A/B at VD12: settle and near times equal within noise; one 2 s shot pair showed more horizon with the new order (one pair only).
- Full far settle is about 9 s at VD12 (generation and meshing throughput). Not touched: a separate perf task if wanted.

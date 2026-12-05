# Stability ledger

Running list for the standing thread "Lead stability, speed and audits". One row per finding: what it is, where, and what
happened to it. Findings come from `docs/AUDIT_2026-12.md` and from each PR's own reading. Update a row in the PR that
changes it. Rows marked **Handed off** belong to a thread's files; do not edit those files from here.

Last updated: 5 Dec 2026 (row 3 checked against main). Rows 2 (#296, merged) and 10 (this PR). The F3 readout (#301) is not a ledger item; the coordinator gave it to another thread.

| # | Area | Finding | Where | Status |
| --- | --- | --- | --- | --- |
| 1 | Saves | An unreadable save file is kept out of writes, so saved edits in its region are not overwritten. The audit's P1 is **already fixed on main**: the `unreadable` set and `reread` are in `region.rs`. | `region.rs` | Fixed on main; the audit's text is stale |
| 2 | Saves | A damaged save file (wrong header, cut short) lost its unread tail on the next write, and the file's own bytes were gone | `region.rs` `parse`, `flush` | **Fixed here**: the damaged file's bytes are copied to `.damaged` (`.damaged.1`, ... for more) before the rewrite. Test: `region::tests` |
| 3 | Saves | A failed save on quit is dropped with `let _ = save_world(...)` in the worker's `Cmd::Quit` | `worker.rs` `Cmd::Quit` | **Resolved on main, no code change**: `App::shutdown()` saves and waits for the result first (`save_world_now`). A failure refuses the first quit and says so; a second quit closes and says that edits are lost. `set_seed()` saves before it changes seed. The worker's own save on `Quit` is a redundant second try, and its error only goes to a channel nobody reads |
| 4 | Saves | Saved edits load only at level 0, so a dug hole can revert past the finest ring (audit P1 #3) | `world.rs` ~121, ~420 | Open, needs an in-game check before a fix |
| 5 | Menus | Stone button labels do not turn orange on hover (both branches of the colour are the same) | `menu/widgets.rs` 289-295 | Open: a visual change, needs the PC |
| 6 | Launch | GPU start-up panics when there is no adapter, surface or device. The panic text is hidden in a GUI build, and the launcher never saw a game that stopped | `render/setup.rs`, `orvale/src/start_error.rs`, `orvale_launcher/src/main.rs` | **Fixed in code, not seen running**: the messages say what to do (#308); the game's panic hook writes `last_error.txt` in the settings folder; the launcher shows the reason when the game closes with a non-zero exit code, or on its next start, then clears it. A real GPU-start failure was not reproduced in the container |
| 7 | Launch | Off Windows and Linux, the game's own RAM read returns nothing, so a terminal run uses the full budget | `terrane_app/src/memory.rs` | Open |
| 8 | Engine | Boundary guard checks only for the word "orvale"; village and item names pass it | `tests/boundaries.rs` | Open: a rule decision for Nate |
| 9 | Settings | The launcher's "Allow cheats" and "Worker threads" settings are never read by the game | `orvale_launcher/src/main.rs` | Open: Nate's call (gate or remove) |
| 10 | Cache | The column cache and tree shards used `lock().unwrap()`, so a poisoned lock would panic every later generation. No code path panics while holding them, so this is defensive only | `gen.rs` | **Fixed here**: `lock_cache()` takes the lock back after a poison. Test: `gen::lock_tests` |
| 11 | CI | No tests run on Windows or macOS; clippy lints only `terrane_core` | `.github/workflows/ci.yml` | Open: Nate's call |
| 12 | Panics | Production `unwrap` and `expect` sweep, orvale crates and engine. Only the GPU start-up panics were reachable on a player's path, and those are handled (#308, #312). The rest are invariants: `plan.rs` landmark search always sets `best` on its first attempt; `region.rs` and `gencache.rs` look up a region they just loaded; the thread spawns run at start-up | `crates/` | Checked, no change needed |
| 13 | Speed | Next hot paths from `docs/engine/PERFORMANCE.md`: `to_dense()` per chunk in `World::padded`, the serial cache read in `World::prepare`, and the whole-region rewrite in `RegionStore::flush` | `world.rs`, `region.rs` | Open. The first two are in `world.rs`, which the audit thread still owns until #76 closes. The third needs a format change and a before/after bench |

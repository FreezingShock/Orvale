# Window loop, threads and player

Read when you touch `app/`, `worker.rs`, the event loop, `player.rs`, or add code to an engine crate. Rules for every change are in `CLAUDE.md`.

## How to work here

- Latest-only data goes through a latest-value slot, not a queue.
- After any engine-crate edit: `cargo test -p terrane_core --test boundaries`.

## Pitfalls

- **Slow data must not share the mesh queue.** The world thread sent the debug stats on the mesh channel; the app takes 48
  messages a frame in order, so the readout lagged up to 44 s after a teleport (#675). Send latest-only data through a
  latest-value slot.
- **State the window depends on must live outside diagnostics.** The first-frame flag that shows the window was set only
  inside the frame-stats block, so with stats off the splash ran to its 8 s cap (#731). Set it in the frame path and test
  with the switch off.
- **A hidden window never paints on Windows.** A window created hidden and shown from the frame loop never appeared (#489,
  reverted by #496); Xvfb paints hidden windows, so the capture passed. Show it at creation. A window-start change needs a
  real Windows run before merge.
- **A tiny move at a large coordinate can vanish from the sweep (4 Dec 2026).** A remainder sub-step of about 1e-8 s
  at y = 10 rounds `feet - d` back to 10, so the cell range came out empty: a body resting on the floor read as airborne
  and showed its falling pose. `sweep` now clamps the range so it always checks the cell it touches. Test
  `standing_still_stays_grounded_over_any_frame_length`.
- **Easing the camera's height lags a fall and snaps past its cutoff.** The ease trails a fall by speed / 18 blocks,
  which passes the 3-block snap cutoff at about 54 blocks per second, so the camera jolted every frame. The height ease is
  for steps on the ground only (`Player::eases_height`).
- **Game words in engine files.** A first door hook put a game crate path in terrane_app/src/app/input.rs and the boundary guard failed; the file had never named the game. Instead: Put a plain flag on the engine's data (Aimed.swings) and keep the game call in the worker or orvale_core.
- **Game name in a file the guard did not list.** A one-line path to orvale_core in script.rs failed core-tests (boundaries.rs), found only after CI. Local cargo test ran before the edit. Instead: Run cargo test -p terrane_core --test boundaries after any edit to an app file, not only the engine crates. Route the name through a file already in KNOWN_BREAKS.
- **A game check in an engine app file trips the boundary guard.** The candle snuff check called orvale_core from terrane_app/src/app/input.rs, which is not a known break, and the boundaries test failed (#1546). Instead: Compute the game rule in worker.rs (a known break) as a flag on Aimed (swings, rests, snuffs) and read only the flag in input.rs.
- **A remesh before the in-flight batch is sent is lost.** The world thread's flowing water called `remesh` (which takes the chunk out of `sent`) before sending the batch already meshed; sending it put the chunk back in `sent`, so a poured source never showed its flow, on main for days (12 Dec, water part 3). Instead: Mark a chunk for meshing after the in-flight batch is sent, as the commands and the fluid do now. Wetness, crops and swing releases still call `remesh` before that send: check them if their changes ever fail to show.
- **Ground from the sky lands on tree crowns.** Herd spawning read Collision::ground_under from y 255 and put sheep on pine crowns (leaves are solid in the collision bits; seen in a headless run, #1065). Instead: Read from just above the generated surface (terrain column height + 2), as creatures::World::surface does.
- **Open-sky chunks are never in the collision map.** A sunlight check walked ground_under from the sky; the all-air chunks above were never sent, so it returned None, nothing burned and no hostile spawned on open ground (#1070, headless run). Instead: Count an unsent chunk as air when asking for open sky (Collision::solid_at, as MobWorld::open_sky). Collision::block also only knows stone, water and air, never leaves.
- **Model groups allow one state per attach.** Stair groups with eight states on floor and ceiling failed model::register (one state per attach per group). The stairs moved to prop blocks with mark_shaped, mark_prop_block and mark_drop_base. Instead: Give each group at most one state per attach. Use a prop block with a shape rule when a block has more states than attaches.

# Pitfalls: chunks, LOD, edits, saves, player, culling, loading

Read when you touch `world.rs`, `chunk.rs`, `lod.rs`, `edit.rs`, `region.rs`, `player.rs`, `cull.rs`, or the loading
threads. The always-read rules are in `PITFALLS.md`. How the code works: `docs/kb/engine/world-and-chunks.md` and `docs/kb/rendering/lod-and-culling.md`.

## Chunks and coordinates

- **Chunks are 32 blocks (`CS`), not 16.** A test that places a chunk by hand must use `CS` for its row sizes. Check
  `crates/terrane_core/src/lib.rs` before writing the offsets.
- **The view is 14 by 6 by 14 chunks, not 13 by 5 by 13.** `lod::select` uses inclusive loops, so each level
  draws one chunk more on the + side and one more up. Comments that say 13 by 13 are wrong. Fix the loop or the
  comment on purpose (`docs/audits/AUDIT_2026-11.md` finding 4). Do not "fix" one side only.
- **Par_map starts threads for every call (`std::thread::scope`).** A spawn costs about 33 microseconds a thread on the
  Linux VM, so a decode split over 22 threads in each batch loses its gain to spawns (2026-12-04 loading thread,
  `memory/sessions/archive/2026-12-04-loading-thread-scaling.md`). Measure with `parbench` before moving small work onto threads.

## Edits and saves

- **Edits show at coarse levels only on the corner voxels.** A coarse cell stands for the finest block at its corner,
  the point the generator samples, so an edit off that corner shows at level 0 only. Coarse chunks read the saves
  when they load (`World::apply_coarse_edits`); a coarse chunk already on screen is not re-cut when an edit lands
  in it. Check in the game that a broken block far away stays broken, and that a placed corner block shows.

## Player and camera

- **A tiny move at a large coordinate can vanish from the sweep (4 Dec 2026).** A remainder sub-step of about 1e-8 s
  at y = 10 rounds `feet - d` back to 10, so the cell range came out empty: a body resting on the floor read as airborne
  and showed its falling pose. `sweep` now clamps the range so it always checks the cell it touches. Test
  `standing_still_stays_grounded_over_any_frame_length`.
- **Easing the camera's height lags a fall and snaps past its cutoff.** The ease trails a fall by speed / 18 blocks,
  which passes the 3-block snap cutoff at about 54 blocks per second, so the camera jolted every frame. The height ease is
  for steps on the ground only (`Player::eases_height`).

## Culling and hidden geometry

- **There are no caves, so cave (connectivity) culling hides nothing.** The generator makes a heightfield: stone under
  the ground, air above, plus trees and landmarks. Measured on seed 7 at four cameras, a flood-fill walk through air
  kept 100.0% of quads. Underground stone already meshes to zero quads. What hides geometry is the view: use the
  frustum (`crates/terrane_app/src/cull.rs`). Revisit cave culling only after the generator makes enclosed air.

- **Game words in engine files.** A first door hook put a game crate path in terrane_app/src/app/input.rs and the boundary guard failed; the file had never named the game. Instead: Put a plain flag on the engine's data (Aimed.swings) and keep the game call in the worker or orvale_core.

- **Limits left after a type widening.** After the u8 to u16 id change the registry check still capped the table at 256 and tests indexed 255 as the last id. Instead: After widening a type, grep for the old limit (256, one byte) in checks and tests, not just the type.

- **Model groups allow one state per attach.** Stair groups with eight states on floor and ceiling failed model::register (one state per attach per group). The stairs moved to prop blocks with mark_shaped, mark_prop_block and mark_drop_base. Instead: Give each group at most one state per attach. Use a prop block with a shape rule when a block has more states than attaches.

- **Game name in a file the guard did not list.** A one-line path to orvale_core in script.rs failed core-tests (boundaries.rs), found only after CI. Local cargo test ran before the edit. Instead: Run cargo test -p terrane_core --test boundaries after any edit to an app file, not only the engine crates. Route the name through a file already in KNOWN_BREAKS.

- **Wall time from callgrind is not real time.** Bench output run under valgrind printed per-level seconds about 50 times too slow; the table looked like a 17 s horizon. Instead: Read wall time from a plain release run of bench (seconds for 3056 chunks). Use callgrind only for instruction counts (Ir).

- **Compare Ir on the same base.** Main moved between the baseline and the measured build, so the first Ir comparison mixed two code states. Instead: Build the baseline from the exact commit the change branches from, then run both in one session.

- **A fast path needs its own same-input case.** The off-thread seed switch skipped itself when the requested seed equalled the open one, so spammed F6 fell back to the main-thread build and save (80-150 ms) several times in 24 presses; a spam script with a short seed list showed it, single switches did not. Instead: Script a spam run with a short repeating list and a per-action time log (script act lines) before calling a fast path done; handle 'asked for what is already open' while a switch is in flight.

- **The HUD hotbar under the glass is the first Slot::Hotbar in hud.slots.** A shift-click flight aimed at the first matching Slot::Hotbar flew to the blurred HUD hotbar, not the Pack's row (PR #990). Instead: Search hud.slots with .rev() for the Pack's own slot; the Pack draws after the HUD hotbar.

## Window loop and threads (moved from PITFALLS.md, 11 Dec 2026, audit phase 5a)

- **Slow data must not share the mesh queue.** The world thread sent the debug stats on the mesh channel; the app takes 48
  messages a frame in order, so the readout lagged up to 44 s after a teleport (#675). Send latest-only data through a
  latest-value slot.
- **Do not tune a time gate from a headless run.** At about 6 fps headless, a 0.3 s timeout fired on 232 of 627 chunk
  releases. Judge real-time constants on the GPU, or count frames.
- **State the window depends on must live outside diagnostics.** The first-frame flag that shows the window was set only
  inside the frame-stats block, so with stats off the splash ran to its 8 s cap (#731). Set it in the frame path and test
  with the switch off.
- **A hidden window never paints on Windows.** A window created hidden and shown from the frame loop never appeared (#489,
  reverted by #496); Xvfb paints hidden windows, so the capture passed. Show it at creation. A window-start change needs a
  real Windows run before merge.

- **A full cube's block id was cut to 8 bits in the app mesher.** terrane_app/src/mesh.rs read the quad's block as (q >> 32) & 255 although the quad keeps 16 bits (32-47). Any full cube with an id above 255 (diorite, calcite, the station blocks) drew another block's art, and nobody saw it until the anvil rendered as bark (12 Dec). Instead: After a u8 to u16 widening, grep every shift of a packed word for its old mask (& 255, & 0xff), and look at a capture of the newest cube block, not only at the stairs.

- **Ground from the sky lands on tree crowns.** Herd spawning read Collision::ground_under from y 255 and put sheep on pine crowns (leaves are solid in the collision bits; seen in a headless run, #1065). Instead: Read from just above the generated surface (terrain column height + 2), as creatures::World::surface does.

- **Open-sky chunks are never in the collision map.** A sunlight check walked ground_under from the sky; the all-air chunks above were never sent, so it returned None, nothing burned and no hostile spawned on open ground (#1070, headless run). Instead: Count an unsent chunk as air when asking for open sky (Collision::solid_at, as MobWorld::open_sky). Collision::block also only knows stone, water and air, never leaves.

- **A remesh before the in-flight batch is sent is lost.** The world thread's flowing water called `remesh` (which takes the chunk out of `sent`) before sending the batch already meshed; sending it put the chunk back in `sent`, so a poured source never showed its flow, on main for days (12 Dec, water part 3). Instead: Mark a chunk for meshing after the in-flight batch is sent, as the commands and the fluid do now. Wetness, crops and swing releases still call `remesh` before that send: check them if their changes ever fail to show.

- **Captures never show streaming.** Capture presets set Pool::instant, so chunks appear at once and the ring bounds are final: every streaming fix since 7 Dec looked clean in captures while Nate still saw holes, stuck coarse LODs and drops in play (13 Dec). Instead: Judge streaming with the windowless stream check (TERRANE_STREAM_CHECK=all, real world thread and pool, counts holes, lag and drops over time), not with a capture. Use captures only for the settled picture.

- **Geometry reaches past its chunk.** Coarse leaf tufts stick up into the chunk above. A per-chunk mask read by fragment position looked up the wrong octant there, and coarse tufts stayed drawn over the finer ring's trees (0.9% of the plaza capture, 13 Dec). Instead: Anything the shader reads per chunk by fragment position must hold for fragments outside the chunk's footprint: set mask bits for octants outside the finer ring (Pool::set_rings), and diff a settled capture against main.
- **Test a face by the cell it fills, not its plane.** LOD ring keep tests used the bare face position; a top face on a ring box's floor read as inside the finer ring, so neither ring drew it and sky streaked through the ground when flying up (13 Dec, #1255). Instead: Test the block a face belongs to (offset along its normal), and capture at heights where terrain tops sit on a chunk line (y=64, camera 128-191).

- **Shared caches duplicate work across threads.** Generator::columns caches a column set, but with no in-flight marker every thread that starts a chunk of the same stack builds the set too. The repeated work grew with the thread count (+42% at 16) and the PC loaded a world slower on 16 threads than on 8 (13 Dec). Instead: Hand out work so items that share a cache entry go to one thread (World::prepare groups column stacks), and count cache misses at several thread counts, not only time.

- **A ring lead must be judged on turns, not only straight flight.** Leading the rings sideways cut straight-flight front lag 3x but made zigzag front lag 17x worse, because each turn faced the side the lead had coarsened. Instead: Run zigzag (and flyup for vertical changes) in the stream check for any selection change, and keep only the direction that wins on every path.

- **A game check in an engine app file trips the boundary guard.** The candle snuff check called orvale_core from terrane_app/src/app/input.rs, which is not a known break, and the boundaries test failed (#1546). Instead: Compute the game rule in worker.rs (a known break) as a flag on Aimed (swings, rests, snuffs) and read only the flag in input.rs.

- **Software-GPU captures wait on the 4 ms chunk intake.** On lavapipe a frame takes about 0.3 s and took only ~48 chunks, so a view loaded over many frames; the first shot also built the spawn plaza (123 s for 4 shots). Instead: Use tools/snap.sh (TERRANE_CAPTURE_DIRECT: starts at the first pose, 1 s intake). Do not time loads on the cloud box with the default budget.

- **Lazy model builds in a draw path.** The villager crowd was meshed on first draw, a 55-90 ms stall that looked like character-select cost (#1807). Instead: Mesh off the main thread at start (crowd::start/collect), and log which screen a slow span is on before blaming one.

- **A chunk cap keeps whatever the build order sends first.** Lowering a gateway trip's hold cap alone would have left the middle ring unheld, because the staged world built coarse first. Instead: Log held chunks per detail level before changing a cap, and judge the saving by bytes, not message count (a near chunk is several times a far one).

- **A coarse surface can sit nearer than the fine one.** Coarse ground one block higher is hit nearer the camera, so it had yielded there while the fine copy faded at its own hit, leaving rows of sky dots (21 Dec). Instead: Keep lod::FINE_FADE under 1 and check ring changes with seamscan at the failing eye, not only its default spot.

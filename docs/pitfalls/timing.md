# Speed and timing

Read when you bench, tune speed, load time or memory. Rules for every change are in `CLAUDE.md`.

## How to work here

- Bench before and after, at least three runs a side, on one base commit. Write cores, seed, measured or read.
- Cloud box: callgrind instruction counts (Ir). Anything timed or visual: the PC.
- New cost goes behind a toggle.

## Pitfalls

- **A timing without its machine is not a result.** Write the core count, the seed and whether it was measured or read
  next to every number. The 4-core cloud box says nothing about thread counts above 4; use callgrind instruction counts
  there, and the PC for anything timed or visual.
  bench at least three times per side and report the spread.
- **Prove a bench can see the change.** `regionbench` printed the same byte counts before and after the u8 to u16 block id
  change, so it does not measure entry width. Run a size bench on the pre-change and post-change commits and confirm the
  numbers differ before you trust it.
- **Bench the binary you changed.** A bench built from the wrong package gave identical Ir three times (13 Dec, water thread): bench is built by -p terrane_core --bins, not -p orvale_game. Instead: Rebuild with the package that owns the bench binary and check its mtime before trusting a before/after.
- **Wall time from callgrind is not real time.** Bench output run under valgrind printed per-level seconds about 50 times too slow; the table looked like a 17 s horizon. Instead: Read wall time from a plain release run of bench (seconds for 3056 chunks). Use callgrind only for instruction counts (Ir).
- **Compare Ir on the same base.** Main moved between the baseline and the measured build, so the first Ir comparison mixed two code states. Instead: Build the baseline from the exact commit the change branches from, then run both in one session.
- **A benchmark shares the card with the launcher's own game runs.** The launcher bakes its panorama pictures by running the game headless at start. A graphics test during a bake would have measured both. The test now waits on panorama::BAKING. Instead: Before timing the game from the launcher, check for other game runs the launcher started (panorama bake, a play in progress).
- **Callgrind can crash on the cloud box.** valgrind callgrind on the bench binary died with a brk segment overflow, so no instruction count. Timing is noisy (25 to 27 s on one box). Instead: Use wall-clock runs (3 each, alternating before and after) and say so, or fall back to a smaller view if callgrind is needed.
- **Lazy noise saves nothing when the branch always runs.** Moving two palette fbm calls into their branches left Ir unchanged (318.36G vs 318.37G). Instead: Check the branch rate with a count before making a noise call lazy.
- **bench 7 understates cache wins.** bench builds a fresh World for each build order, so a cache shared between column sets (TERRANE_RING_FROM_CACHE) gets few hits there; Ir fell only 3.3%. Instead: Judge a cross-chunk cache on parbench and the PC load log as well as callgrind bench.
- **A derived cost figure needs its own count.** The 11 Dec audit said shape ran about 7 times per column by dividing all shape calls by columns built; the real cause was a 7-block shore ring (about 2,116 samples per 1,024-column set). Instead: Count the thing you claim (calls per set from callgrind's caller list), not a ratio of two totals.
- **A per-thread cache of noise corners is not faster (4 Dec 2026).** A direct-mapped cache of the four lattice values per
  cell hit 95% of the time on a column set and was still no faster: the thread-local lookup costs about what the four hashes
  do. Each `value` call is bound by 64-bit multiplies, not by memory. For a real gain, compute the corners once per column
  set and pass them down, rather than looking them up per call (`memory/sessions/archive/2026-12-04-speed-terrain-noise.md`).
- **Do not tune a time gate from a headless run.** At about 6 fps headless, a 0.3 s timeout fired on 232 of 627 chunk
  releases. Judge real-time constants on the GPU, or count frames.
- **Measure which setting costs before you tier presets.** The first graphics presets guessed that render distance and leaf quality drove cost; PC runs showed Medium and High within 6%, and a one-at-a-time bisect found clouds (about 18%) and leaf quality were the real levers. Instead: Bisect each candidate setting alone on the target GPU first, then build the tiers. A still-pose benchmark also cannot see streaming or memory cost of a long view, so check load separately.
- **Par_map starts threads for every call (`std::thread::scope`).** A spawn costs about 33 microseconds a thread on the
  Linux VM, so a decode split over 22 threads in each batch loses its gain to spawns (2026-12-04 loading thread,
  `memory/sessions/archive/2026-12-04-loading-thread-scaling.md`). Measure with `parbench` before moving small work onto threads.
- **Shared caches duplicate work across threads.** Generator::columns caches a column set, but with no in-flight marker every thread that starts a chunk of the same stack builds the set too. The repeated work grew with the thread count (+42% at 16) and the PC loaded a world slower on 16 threads than on 8 (13 Dec). Instead: Hand out work so items that share a cache entry go to one thread (World::prepare groups column stacks), and count cache misses at several thread counts, not only time.
- **A fast path needs its own same-input case.** The off-thread seed switch skipped itself when the requested seed equalled the open one, so spammed F6 fell back to the main-thread build and save (80-150 ms) several times in 24 presses; a spam script with a short seed list showed it, single switches did not. Instead: Script a spam run with a short repeating list and a per-action time log (script act lines) before calling a fast path done; handle 'asked for what is already open' while a switch is in flight.
- **Lazy model builds in a draw path.** The villager crowd was meshed on first draw, a 55-90 ms stall that looked like character-select cost (#1807). Instead: Mesh off the main thread at start (crowd::start/collect), and log which screen a slow span is on before blaming one.
- **Software-GPU captures wait on the 4 ms chunk intake.** On lavapipe a frame takes about 0.3 s and took only ~48 chunks, so a view loaded over many frames; the first shot also built the spawn plaza (123 s for 4 shots). Instead: Use tools/snap.sh (TERRANE_CAPTURE_DIRECT: starts at the first pose, 1 s intake). Do not time loads on the cloud box with the default budget.

- **near_done ignored the batch in flight.** near_done fired with near chunks still meshing, so 8 near threads looked 170 ms faster with nothing meshed. Instead: Count the batch in flight, and read near_in (render side took them).
- **Compare one camera with drops lying and picked up.** After a big sweep the before/after frame times mixed two views (wheat, then bare soil). Instead: Give pickup_range and time the same view again; that isolates what the drops cost.

- **More mesh threads can stall frames and finish no sooner.** 12 mesh threads in play gave 78-95 frames over 50 ms a run, 5 gave 17-21, and the world settled no later (PC, 21 Dec). Instead: Try fewer threads before hunting for a slow function when every span of a slow frame is stretched at once.

- **A big actor upload is geometry rebuilt every frame.** 200 lying drops were 300k vertices (10 MB) a frame; the cost showed as char_prof upload. Instead: TERRANE_CHAR_PROFILE=1 upload above 1 ms: put the mesh on the GPU once and send a small record (drop_gpu.rs, skin.rs).
- **One run of a bench is not a comparison.** Load and memory run once were noise; on the PC one of three gallery and plaza runs was 20% faster than the other two. Instead: Run at least three times a side, report the spread, and set limits from it.

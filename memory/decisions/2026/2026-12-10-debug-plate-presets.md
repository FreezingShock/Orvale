# The FPS plate grows into the F3 panel, in three presets

Status: Decided (10 Dec 2026, "Overhaul F3 and merge with FPS plate" thread; Nate asked for a full overhaul of F3 integrated with the FPS menu).

## Decision
- One plate, not two. The FPS plate is the header row of a bigger plate. F3 steps `fps::Preset`: FPS only, Compact, Full, then back. The plate eases wider and taller (`readout::Layout::step`), and the rows come in one after another. The coordinates plate above it stays in every preset (the 5 Dec layout stands).
- Compact is one column: a frame-time graph, 1% low, CPU, GPU, then biome, chunk, chunks drawn and loaded, mesh queue. Full is two columns in five titled sections: FRAME TIME and WORLD on the left; TARGET, RENDER and SYSTEM on the right. It fits a 720 pt screen (a test checks it).
- The graph is the last 120 frames, one bar each, green at 60 fps or better, gold up to 30 fps, red under 30. Its vertical scale steps (33, 67, 133, 267, 533 ms) so it does not jitter. History is a fixed ring of 240 frames (`hud/frame_graph.rs`): pushing a frame allocates nothing.
- The rows are built as a `Layout` four times a second and when the preset changes, not every frame. The 1% low and worst frame sort the ring on that same tick. CPU time is the frame's own work minus the surface acquire and present waits; "Display wait" is those waits.
- GPU ms reads the GPU pass timer. Changed 10 Dec (superseding the first version of this line): the timer is OFF by default. `TERRANE_GPU_TIME=f3` arms it only while the preset is Compact or Full; `=1` arms it always. A first PC bench saw no cost (p50 4.83 vs 4.82 ms), then a verified rerun saw p99 of 24 to 34 ms with `=1` against 5.5 ms without. The first suspect is the stderr print every 60 samples, now written from its own thread. `f3` becomes the default only after a PC run shows its p99 clean.
- Ping is gone from the panel (the game has no network). Yaw and pitch share a row. Daylight (from the sky clock) replaces a light level, which the app cannot read cheaply.
- The preset is not saved: F3 starts on FPS only each launch. Options and settings files are untouched (another thread owns them).
- Capture presets: `fps_counter` (plate), `fps_compact`, `fps_debug`/`fps_aim`/`fps_ram`/`fps_full` (full). Script check: `expect debug fps|compact|full`.

## Why
BetterF3 and the Sodium/Iris-era F3 screens group by topic and add a frame graph; the old panel was one 24-row list with dividers and no history.

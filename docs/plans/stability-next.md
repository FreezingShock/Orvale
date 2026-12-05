# Stability and speed: next steps (written 5 Dec 2026)

Status: plan only. No code was started from it. Written while the owner's weekly usage was almost used up, so each
step says what it costs and what it depends on. Pick up in this order when the week resets.

## Landed this week (for reference)
- #296 damaged saves keep their bytes before a rewrite. #302 poisoned cache locks still usable.
- #308 actionable GPU start messages. #312 start-error file (`last_error.txt`) and panic hook. Code only, not yet seen
  on the PC.
- #317 a region that cannot be written does not stop the others. #320 speed candidates measured, two not worth it.
- #321 TRN4 names. #322 TRN5 appended batches: one changed chunk 3.76 ms and 310,985 bytes down to 0.011 ms and 804
  bytes (`regionbench`).

## Open checks (need the PC or the Mac, not code)
1. **Forced start failure on the PC.** Make the game fail to start (no adapter, or a bad `WGPU_BACKEND`) and confirm
   the launcher shows the reason and the hint, and that `last_error.txt` is written next to the logs. Also confirm the
   launcher's error line fits a long reason. Not run yet: `WGPU_BACKEND=dx12` did not force a failure on Linux.
2. **Mac pass for the same check**, with the coordinator adding it to the Mac run.
3. **TRN5 on a real save.** Load a save made before #322, play, quit, relaunch, and check the edits are there. Then check
   that `d.*.trn.damaged` copies appear only when a file is actually damaged.
4. **Older build and a TRN5 file.** Put a TRN5 save in an older build's folder and confirm it keeps a `.damaged` copy and
   does not lose the file. Reasoned, never run.
5. **Open GPU questions (from the ledger):** plant stall of 0.8 to 1.6 s near crops, centre-screen shading seam in plaza
   close-ups, overdraw A/B. These need a real GPU run (the capture mode on lavapipe can miss them).

## Speed: cold generation and meshing (next target)
Bench numbers say cold generation and meshing cost 0.6 to 1.9 ms per chunk. Profile before changing anything.

1. Run `cargo run --release -p terrane_core --bin bench -- 7` (about 16 s) and record the per-level times. Run it three
   times and keep the spread, because run-to-run noise was 0.3 s in the last round.
2. Profile with `perf` (Linux) or `cargo flamegraph` on the same seed. Sort by self time inside `world.rs`
   (`prepare`, `padded`), `mesh.rs` and `terrain.rs`. Write the top five functions down with their share.
3. For each hot function, write one candidate change with a toggle, then bench before and after. Ship only changes that
   give more than 5 percent and keep `orvale_core::digest` unchanged for seeds 7, 2026 and 1.
4. Do not touch `world.rs` while another thread has an open PR on it. Check the open list first.

## Cost notes
- Profiling and the bench are cheap in usage (a few commands). Writing many feature plans is not needed for this step.
- The open checks in 1 to 5 can be done by the owner in one sitting on the PC, using the presets in `docs/REFERENCE.md`.

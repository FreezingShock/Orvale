# Session: connected ground on by default

## Made
- `blend_enabled()` (terrane_app/src/block_art.rs) is on unless `TERRANE_BLEND` is `0` or `off`.
- Startup log and comments updated to match (worker.rs, world.rs).
- Decision note: memory/decisions/2026-12-10-connected-ground-default.md.

## Verified (and how)
- `cargo test -q -p terrane_core` passes, including the boundary guard.
- `cargo build --release -p orvale_game` finishes (one unused-import warning, `Mat4`, not from this change).
- Headless lavapipe capture, preset `blend_side`, lab on (`TERRANE_BLEND_LAB=1`), blend off vs on:
  pixels differ. Frames in /mnt/project-files/blend-default/ (off_/on_ side_grass, side_path).
  The on frame shows the grainy path-to-dirt edge; the off frame shows a hard step.
- Startup log prints `connected ground: on` with no env var set.

## Not verified
- GPU look and perf on Nate's PC. The PC bench on main is the check that matters (coordinator queues it).
- No A/B on mesh time after this change; #931 bench already showed about +15% mesh time on the cloud box, noisy.

## Next
- PC bench on main after merge; report mesh and fps numbers from the queue.

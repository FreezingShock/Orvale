# Coverage masks instead of staged ring bounds

Status: Decided (13 Dec 2026, thread "Overhaul chunk loading and LODs"; supersedes memory/decisions/2026/2026-12-09-staged-ring-bounds.md, which stays behind `TERRANE_COVER=off`).

## Decision
- Every drawn chunk carries a coverage mask in its instance code (bits 21-29, `pool::MASK_SHIFT`): one bit per octant
  that says the finer level draws that eighth (its finer chunk, or all eight of that chunk's children, is on screen,
  empty chunks count), and a parent bit that says the coarser chunk over it is drawn. `Pool::cover_mask` works it out;
  inserts, drops and reveals refresh the parent, grandparent and children.
- The crossfade (`lod::keep_masked`, mirrored in `shader.wgsl` `ring_keep`/`leaf_ring_keep` and `water.wgsl`) lets a
  coarse chunk yield only where its octant is covered, and a fine chunk fade only where its parent is drawn. Ground can
  no longer be handed to a level that has nothing there, whatever the ring bounds say.
- So the world thread sends the newest ring bounds at once (no `lod::staged`, no 6 s wait), and drops a stale chunk only
  once the wanted chunks over its ground are sent (`worker::ground_drawn`).
- An octant whose finer chunk is outside the finer ring counts as covered (`Pool::set_rings`). Its own fragments are
  never inside the finer ring, but geometry that reaches past its chunk reads the bit by position.
- New ground shows as soon as it arrives. The reveal hold (wait for the front, up to 3 s over 160 blocks) is off;
  `TERRANE_REVEAL_HOLD=on` brings it back. The rise or glow still plays on the chunk itself.

**Why:** the windowless stream check (`TERRANE_STREAM_CHECK`, real world thread and pool, 13 Dec, 4-core box, seed 7)
measured on main: holes up to 37% of the ground during a 90 blocks/s flight at view 12 (all from ring bounds), 28 s to
clear after stopping, and a quarter of the spawn view held hidden by the reveal. With masks: holes 0.08% mean in that
flight, 0.03% after stopping, spawn view complete 4.8 s sooner at view 12 and 3.8 s sooner at view 6. The settled picture
matches main (capture diffs within run-to-run noise).
**How to apply:** any new per-chunk data the shaders read by fragment position must hold for fragments outside the
chunk's footprint. A streaming change is judged with the stream check, not with captures (they set `Pool::instant`).
Not yet measured on Nate's PC.

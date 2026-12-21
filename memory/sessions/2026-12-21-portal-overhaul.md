# 2026-12-21 portal overhaul: solid swirl, walk straight through

Nathan's ask: a far better, more voxelized, swirly portal that cannot be seen through and moves at every stage; the
permanent Garden portal; near and far looks; walk in and pop out the other side with no lag.

## Found
- The portal was made of particles, and particles fade within 2.2 blocks of the eye and vanish within 0.7: that is why
  it could be seen through and "walked through". The colour wash then came after the arrival, over the new world.
- The first conjure built the Garden's `WorldPlan` on the main thread: 299 ms on the busy 4-core cloud box. It matches the
  one-off 240 to 270 ms frames of the PC stress runs, but that link is not proven there.
- The walk-in threw away every drawn chunk and uploaded the held ones after it (PC: about 100 ms median, 200 ms worst).
- The 1280-message hold counted collision and plants too, so the home world stopped loading 24 blocks out.

## Made
- `terrane_core::gateway`: voxels on one grid (frame, disc, dark sheet, loose blocks), `wake`, `standing`, `exit`,
  `follow`, swept `crossed`. Coarser cells past 48 blocks.
- `app/travel.rs`: `Parked` (second pool, water, collision) filled 1.5 ms a frame; the walk-in swaps it in; `Carry`
  keeps speed, view and place. `TERRANE_DIM_PARK_MS=0` is the old way.
- `app/gateway.rs`: `Veil`, the swirl over the screen under the HUD, 0.3 s, held (6 s at most) while the ground is missing.
- Permanent return portal; the plan is built in the background; pointing at a slot on the wheel already starts its world.
- Scripts `portal_stages.input`, `portal_home.input` (replace `thinway_conjure.input`).

## Verified (how)
- `terrane_core` and `orvale_core` thinway tests, new ones for holes in the swirl, stillness, and running through it
  at 2 to 25 blocks a second and 10 to 240 fps.
- Both scripts on lavapipe, seed 7, frames looked at: in, out, first person, and the chase camera at home. Swaps 0.6 to
  1.1 ms with 149 to 307 chunks already on the GPU and the ground ready; the rest uploaded 4 to 9 ms later (software
  renderer at 1 fps, so only the order of events counts).
- The scripts first stood at fixed coordinates; main's new trees put a maple there and the walk-in missed. They now
  conjure at the spawn point and walk in with W.

## Not verified
- No real GPU: look under bloom, frame times at the crossing, VRAM with two worlds held.
- Sound at the new timings. Walking in the moment it opens on the PC (does the veil have to wait, and how long?).

## Next
- PC: `dimension_stress.input` with `TERRANE_DIM_LOG=1`, default against `TERRANE_DIM_PARK_MS=0`; read `dim: swap`, `dim: full`,
  `dim: veil` and the slowest frame.

## Lessons
- Fixed coordinates in a script break when the terrain changes: `docs/pitfalls/input-scripts.md`.
- `click` can miss a title button on a slow renderer: `docs/pitfalls/input-scripts.md`.
- Particles fade near the eye, so never build a solid thing from them: `docs/pitfalls/look-and-rendering.md`.

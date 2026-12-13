# GPU skinning on by default (13 Dec 2026)

## Made
- `TERRANE_GPU_SKIN` defaults on; `0`/`off` goes back to the CPU path. Unit tests keep the CPU path (`cfg!(test)`),
  since they read `Frame::world`.

## Verified (and how)
- PC run (coordinator relay, main d689fbd8, 1080p, seed 7, p50/p99 ms, skin 0 vs 1): mob_poses 5.18/6.34 vs
  5.38/6.63; mob_wild 5.29/6.47 vs 5.24/6.51; mob_fight 4.94/6.21 vs 5.11/6.40; mob_hostiles 5.12/6.39 vs 4.94/6.45.
  No panic or validation lines; images match (0-15 px over 2). No frame-time change at these few creatures (within
  noise); the CPU saving (~0.02 ms per near creature) shows at crowds. terrane_app lib tests pass.

## Not verified
- Mac (Metal) not run. TERRANE_GPU_PARTICLES (#1267) never ran on the PC (session limit); stays off.

## Next
- Mac launch with the default on; PC run of TERRANE_GPU_PARTICLES (water_mouth, pour_beside) before flipping it.

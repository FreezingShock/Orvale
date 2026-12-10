# Sky fps drop: half-resolution sky (10 Dec 2026)

Status: toggle, default off. Bench on the PC before turning it on.

## Made
- Cause (by reading code): the sky pass (`fs_sky`, shader.wgsl) runs `sky_full` on every pixel with no depth
  pre-check beyond the early depth test. For sky pixels that is a 20-40 step cloud march with detail noise and light
  steps, plus stars (3 layers and constellations) and aurora at night. Looking at the ground, sky pixels are few,
  so frames are fast. Looking up, most of the screen is sky, so frame time jumps. Fast panning sweeps between the
  two, which reads as the fps swing and the lag.
- `TERRANE_SKY_HALF=1` draws the sky at half width and height (`sky_half.wgsl`, `sky_half.rs`), then composites it
  over the frame before the water, depth-gated the same way. Ground texels whose 2x2 block has geometry get only a
  gradient, so ground frames stay cheap.
- Not changed: godrays (32 samples per pixel, full screen whenever the sun is on screen), cloud quality defaults.

## Verified (how)
- `cargo build -p orvale_game` and `--release` pass on the Linux box (11 existing warnings, none in new files).
- `cargo test -p terrane_app -- sky_half` passes (shader parses and validates; flag values).
- Headless capture on lavapipe, presets sky_clouds and sky_night, flag off vs on: the half-res picture matches
  in layout and colour. Mean luma difference about 1.7 of 255. Horizon fringe found and fixed (black from discarded
  texels bleeding in bilinear filtering). Captures: /mnt/project-files/sky-fps/.

## Not verified
- Speed. Lavapipe is software; no timing here. Needs a PC bench: sky view and ground view, F3 ms, before and after.
- Star softness at half res (stars are sampled at half texel size, then filtered). Looks fine in the night capture, unchecked on GPU.
- Pan stutter: not diagnosed. The per-frame cost swing explains the fps swing; a separate spike (mesh upload or culling)
  is not measured.

## Next
- PC bench via the PC queue thread: `TERRANE_SKY_HALF` off vs on, sky and ground views.
- If the gain is real, make it the default and consider godrays at half res (it is additive and smooth).

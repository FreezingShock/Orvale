# Crop FX toggle and sweep script fixes (19 Dec 2026)

## Made (after the PC A/B of main with #1703, coordinator's note)
- `TERRANE_CROP_FX=off` now turns off every crop effect: burst, hand hit-stop, sparkle, cut sound, and also the drop stream
  (stagger and sideways bend) and the "+N" counter. One reader, `orvale_core::crop_fx::enabled()` (OnceLock); the app flag
  `crop_fx_on` and `Hud::pick_up` both use it. Before, the counter and stream stayed on (+21 on vs +20 off).
- `crop_sweep.input`: pre-roll cuts a spare row (12 cuts earn Hearth Level 1), waits 9 s and checks `expect card closed`, so the
  Hearth Level Up card no longer covers the counter. Four quick shots (40 ms apart) after the first cut stand in for a short
  clip. Two close shots at the end hover 2 blocks over uncut wheat for the ripe sparkle.

## Frame rate in the field (6-28 fps at sweep start, 47 at the end on the PC)
- The A/B sheet shows the same low fps with the effects ON and OFF (sweep_0 85 fps, then 6-28 on both sides), so the drop
  is not this feature: it starts with the first cuts. Likely cause (unverified): each cut edits a chunk of 400 ripe wheat props, and the prop
  layer rebuilds its instances, plus the world thread re-meshing under the sweep. The new per-frame work is tiny (a worker
  look of 72 cells four times a second, 4 particles a look, a counter of three text lines) but was not profiled on the GPU.
- To isolate: run crop_sweep.input on main before #1699 (2fab603) and on current main, same seed and script, and read the frame
  log (`TERRANE_FRAME_LOG`) for the cut seconds. The script runs on old main (it only needs TERRANE_FARM_LAB).

## Verified (how)
- Ran crop_sweep.input twice on the cloud box (Xvfb + lavapipe), CROP_FX on and off: both complete, `expect card closed` passes
  in both. Sheet: /mnt/project-files/crop-break-feel/ab2/on_left_off_right.jpg. Lavapipe frames are 0.4-1 s, so burst,
  counter and sparkle timing in stills is not meaningful there.

## Not verified
- Anything on the real GPU: burst vs off difference, hit-stop, sparkle at 2 blocks, the fps cause above.

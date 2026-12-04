# Noon exposure fix (4 Dec 2026)

After #140, PC captures showed midday too pale: a high, near-white sun struck top faces head on and washed the
plaza to white. The high sun is now warm (0.80, 0.66, 0.50) and reaches that colour later (sun height 0.70), the
summer boost is 6% (was 12%), and the day sky ambient is a little lower.

Verified: headless lavapipe captures of noon_village, season_summer and sky_golden; compared with the pre-#140
noon_village PC capture. Not verified: the PC GPU look after this change.

Also in this PR:
- World time is saved per world in `saves/seed_<seed>/time.txt` (`WorldTime::to_text` / `from_text` in
  terrane_core). It is written every 10 s, on a seed change and when the app drops the sky. Capture runs never
  read or write it. Unit-tested round trip; not seen across a real restart.
- The date and time pill moved to the top centre so it no longer overlaps the Hearthbook button (Nathan).
  Checked in a headless noon_village capture.
- Night sky seams (Nathan's GPU shots: hard rectangular panels in the galaxy and clouds, stripes in the aurora).
  Cause: the float hashes (`fract(p * k)` amplified) gave a cell corner different values from each side of an
  edge once the GPU fused `(i + 1) * k` differently, so value noise broke into panels. ah21/ah31 are now PCG
  integer hashes on the input's bits (-0.0 folded to 0.0). The aurora's height slices take the per-pixel jitter,
  and the sky gets half a step of 8-bit dither. New capture preset `night_sky_up`. Lavapipe never showed the
  seams, so the fix is checked only for "still looks right" headlessly; the PC GPU must confirm the seams are gone.

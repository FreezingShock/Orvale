# Inland fill (13 Dec 2026)

## Made
- `terrain::inland_fill` / `open_sea_at` (12 rays at 24/64/128 blocks, 8-block grid, bilinear blend, thread-local
  memo), in `coarse_height` and `shape` (DIP_MAX 6) and `drain_height` (DRAIN_DIP_MAX 40). Toggle
  `TERRANE_INLAND_FILL=off`, in `gencache::WORLD_TOGGLES`.
- Cause it fixes: the PC "round lagoon" at seed 7 near -330,780 was inland ground 1-5 under the sea flooded as sea
  round a river (also the pond delta of #1273).

## Verified (and how)
- hydromap seed 7 (-330,780): rivers now join and reach the sea; captures on/off at the pool and two new river lakes:
  /mnt/project-files/watersheds/inland-fill/.
- `cargo test --release -p terrane_core -p orvale_core`: all pass. lod_match land 631/2815/647.
- Bench quick (4-core cloud, wall, noisy): off 5.92/6.41 s, on 6.30/5.79 s: no measurable change.
- Tried: DIP_MAX 40 in the fine height filled part of a 9-deep bay near spawn (seed 7 228,190) and pushed
  water_depth's mean to 1.004 (limit 1.0); a hard depth cut-off made 8-block cliffs (ocean.rs seam test).

## Not verified
- GPU look; PC load bench on vs off.

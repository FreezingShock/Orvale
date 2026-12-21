# Valley depth capped at the planned 15-35; valley sides vary

Status: accepted (Nathan, 13 Dec 2026 05:00 UTC: "why are these huge mountain sides or super smooth terrain still
persisting in this world generation?"; the 12 Dec answers set mountain valleys at 15-35 deep, gorges 40-60 only in dry
country).

- `rivernet::graded_level`: the sea grade (`sea_cap`, sea + 0.6 per drainage step for the last 12 steps) never pulls a
  river deeper than `cap_at` under its node's ground. Before, a stream on a 150-block coastal plateau sat at ~51, so
  its valley was 100 deep. Now it stays in a valley of the planned depth and reaches the sea in falls where the land
  itself comes down (falls only from real height differences, as decided earlier the same day).
- `rivernet::sample`: each segment's floor stays within `Seg::cap` of the land under the point, the allowed depth
  falling to zero at the edge of the segment's box (`Seg::reach`). The cone used to stop at the box edge as a cliff.
- `SIDE_NOISE` 0.35: valley wall steepness varies with a slow noise (`salt::VALLEY_SIDE`), so sides have spurs and bays.
- A trail column that `seal_bank` lifts to hold a pond is the pond's bank (sand), not path.
- Cost: LOD land mismatch at seed 2026's mountain square 2554 -> 2800 (limit 2850); seeds 7 and 1 unchanged or lower.

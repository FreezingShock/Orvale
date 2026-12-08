# Mountains: crags instead of benches

Status: Decided (8 Dec 2026, Nate: "the terrace look does look good for highlands but not mountains")

- Highland terraces (`landform::terrace`, 6-block benches in dry country) stay as they are.
- On mountains (`mountains` mask above 0.2) the benches are switched off (`bench_w` in `terrain::base_parts`).
- Mountains get ridged crags and scree in `landform::extra`: `ridged` with 4 octaves at 0.047 (amp 16) and 2 octaves
  at 0.13 (amp 3), scaled by the mountain mask and by altitude (sea+8 to sea+50). Salt `MOUNTAIN_CRAG` = 0x5BA.
- Crags sit in `extra`, not in the raw height, so trails still route over smooth ground (the trail grade test needs this).
- Cost: seed 7 gen bench (576 level-0 cells, callgrind Ir) 16.00G before, 16.68G after (+4.3%).
- LOD seam limits (`tests/lod_match.rs`) now 721 / 2600 / 680 for seeds 7 / 2026 / 1. Seed 2026 is the one to watch on GPU.

# Spawn village: farms, roads and trails near spawn

Status: Decided

- The spawn village gains three wheat fields, an orchard, a pasture with haystacks, a pond, a market, two houses
  (farmhouse, miller's house) and a chapel spire. Roads run from the disc edge to each field gate, and taper.
- Every field ring sits within 42 blocks of spawn. `gen.rs` culls landmark content by a circle of radius
  40 + 2 + cell, so anything past that is cut off at the corners.
- Engine change: `terrain.rs` narrows landmark trails near spawn. Half-width is 1.0 block at 60 blocks out,
  rising to 2.5 at 130. Trails outside 130 blocks are unchanged. This changes generation near spawn for every seed.
- The wide tan bands in the top-down sheet are desert sand from the biome, not trails. They are not changed.

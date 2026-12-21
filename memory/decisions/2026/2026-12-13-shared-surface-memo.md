# Shared surface memo on by default

Status: accepted (coordinator relaying Nate's overnight rule "10x faster or prove the limit", 13 Dec 2026 06:47 UTC).

- `Terrain::surface` reads and fills a memo shared by all threads; results are identical (pure function of plan and
  point; digests checked). `TERRANE_SURFACE_SHARED=off` restores the old path. Construct with `Terrain::new(plan)`.
- Needs a PC load bench (24 threads) after merge; turn it off by default if the PC is slower.

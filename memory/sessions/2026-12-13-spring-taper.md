# Spring heads taper (13 Dec 2026)

## Made
- `rivernet::Seg::spring` (first wet segment whose main upstream is dry) and `Near::taper`: the water's half-width and
  the channel's sloping edge narrow near the head (`landform::river_under` channel smoothstep). Toggle
  `TERRANE_SPRING_TAPER=off`, in `gencache::WORLD_TOGGLES`.
- `seal_bank`: an islet top sunk under the sea now takes the Ocean biome (tests/ocean.rs caught a Meadow column at
  height 46 under sea water at seed 1 714,-18 once the narrower heads left more such columns).

## Verified (and how)
- Probe seed 9257 -1514,2201: head water 2-3 wide vs 5-6. Captures before/after at the spot (top and low):
  /mnt/project-files/watersheds/spring-taper/.
- `cargo test --release -p terrane_core -p orvale_core`: all pass. lod_match land 631/2815/634.
- First try narrowed `Seg::half`/`plain` too: that moved the valley floor and broke trail_profile (seed 2026 70,-25);
  narrowing only `Near` keeps the valley identical.

## Not verified
- GPU look on the PC.

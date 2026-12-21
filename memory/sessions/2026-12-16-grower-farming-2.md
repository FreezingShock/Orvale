# 2026-12-16 Grower farming, part 2

## Made
- Growers fill gaps in crop rows: re-till the ground (wet tilled dirt) and sow the neighbours' crop free. They take up to 4 bone meal from the barrel on a deposit trip and feed unripe crops when no ripe crop or gap is left.
- `sites` finds gaps per chunk; `Event::Till`/`Fertilize` -> `Cmd::Till`/`Feed` in the worker, which does the final checks (tillable, water within 4, 2 crop neighbours).

## Verified
- `cargo test -p orvale_core --lib villagers` (37 pass incl. the new till/meal test); `cargo check -p terrane_app` compiles on Linux.

## Not verified
- Not seen running; gap detection stays within one chunk (a gap at a chunk edge is missed); the village barrels (#1477) were not merged when written; scan cost on crop chunks not benched.

## Next
- Barrel-backed trade stock; fetching bone meal with empty hands; capture preset with a bin, barrel and field with gaps; real-village check once #1477 is in.

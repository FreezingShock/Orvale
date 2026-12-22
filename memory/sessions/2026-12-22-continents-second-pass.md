# Continents, second pass (mountains, rock beds, 3D cliffs)

## Made
- After Nathan disliked the first version: ridge-and-summit ranges with gullies, calmer lowlands, rock and scree on
  slopes, tilted rock beds, gorges kept dry with treeless floors and broken arches.
- After he called the cliffs flat: `cliffs.rs`, three-dimensional overhangs, hollows and stalactites. Two styles
  (`TERRANE_CLIFFS`), default is fewer, bigger shapes; his pick is open.
- All still behind `TERRANE_CONTINENTS=on`.

## Verified (and how)
- `cargo test --release -p terrane_core -p orvale_core` and `clippy -p terrane_core -D warnings`.
- Headless software renders on seeds 7, 2026, 1.
- Speed: `bench 7` (quick) continents off 5.3-5.7 s, on 5.9-6.7 s generation; it does not reach any cliff. Timed
  864 chunks at three cliff sites: 1.06-1.16 s with cliffs off, 2.24-2.68 s with them.

## Not verified
- Nothing seen on a real GPU. No clean side profile of an overhang against the sky in the renders.

## Next
- Take Nathan's style pick, delete the other. Cheaper cliff sampling. Overhangs at distance (LOD 2 and up).

## Lessons
- bench 7 never reaches a cliff

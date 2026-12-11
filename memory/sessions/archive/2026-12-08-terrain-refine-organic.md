# Terrain refine: organic relief (8 Dec 2026)

## Made
- Open plains get gentle bumps (`PLAIN_ROUGH_BLOCKS` = 6, low-frequency fbm, salt `PLAIN_ROUGH`), faded out
  inland-to-coast with a broad-height gate so the shore never changes. Breaks flat stepped meadows.
- The steep-bank threshold is now the named constant `CLIFF_SLOPE` (= 3, same behaviour as before). Lower it for
  more exposed rock on cliffs and steep sides; flat tops keep their grass.
- Salts `PLAIN_ROUGH` and `ROCK_CAP` added in `salt.rs` (ROCK_CAP is reserved, not used yet).

## Verified
- `cargo test --release -p terrane_core`: 247 passed, 0 failed, 2 ignored (this container, Linux).
- Two failures seen and fixed on the way: `lod_match` (fine bumps; fixed by a 0.02 frequency) and `ocean`
  (bumps cut the shore; fixed by the inland gate).

## Not verified
- No bench (before/after cost) yet. Nate asked for it.
- No before/after captures at his coordinates. No GPU check.
- The world changes for every seed. Digests for seeds 7, 2026, 1 change too.

## Next
- Bench cost with `bench` (core count and seed written down). Captures at the four screenshot coordinates under
  /mnt/project-files/terrain-refine/. Tune `PLAIN_ROUGH_BLOCKS` and `CLIFF_SLOPE` by eye.
- Consider a rock cap (`ROCK_CAP`) so some steep spots keep grass on top, as Nate asked for grass-topped cliffs.

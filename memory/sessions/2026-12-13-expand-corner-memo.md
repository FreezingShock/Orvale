# 2026-12-13 Expand: memoised ground corners, four corners per quad

## Made
- `GroundColor::corner_rgb` memoises each corner colour per chunk (corners -2..CS+2). Every face and vertex touching a
  corner used to re-read four columns (linear set search + 4 Column copies).
- `expand` builds a quad's four corners once and emits the six vertices from them (it built six, two twice).
- New ignored bench `leaf_budget::expand_digest`: expand time over the bench view plus an FNV digest of the Fancy output.

## Verified (and how)
- Output byte-identical: Fancy expand digest 9310184e4f9552a2 before and after (seed 7, bench view, 3056 chunks).
- Cloud box (4 cores), one thread, sets already cached: Fast expand 625 -> 214-221 ms (2.9x); Fancy 1162 -> 755 ms (1.5x).
  First pass (generates 251 rim column sets) 1.50 -> 1.08 s.
- `cargo test --release -p terrane_app`: 371 passed.

## Not verified
- Not run on a GPU. No visual change is possible (same bytes), but the in-game mesh-thread time on the PC is unmeasured.

## Limits found (not 10x)
- Core `mesh_padded_core` is 14.5G Ir of the bench view (4.75M Ir per chunk); the rest of `mesh_seams` is worldgen of
  padding chunks (owned by the worldgen/rivers threads).
- Fancy cards: 2.7M of 4.6M view quads; after this PR they are ~70% of expand time. The floor is writing 96 bytes x 6
  per card; the real lever is `TERRANE_LAZY_CARDS=1` (4.2x fewer card quads), which needs the PC flight A/B.
- Rim chunks generate ~250 neighbour column sets only for grass colour (~0.4 s per bench view). Grass needs height, so
  a grass-only path saves little.

## Next
- PC A/B of `TERRANE_LAZY_CARDS=1` (stream_fast_flight + forest_edge), as in VERIFY_PLAN section 7 row 9.

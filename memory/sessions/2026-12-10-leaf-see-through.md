# Leaves see-through on Fancy (10 Dec 2026)

## Made
- Quality 3 (Fancy) no longer builds inner leaf faces while fins are on (`worker.rs`, `inner_leaves`). Those faces sat
  between neighbouring leaf blocks and made Fancy canopies read as solid walls (Nate, 10 Dec).
- Dense leaf face holes near the eye 0.12 -> 0.30 (`FACE_HOLES`), so a leaf block reads as see-through.
- `TERRANE_LEAF_FINS=0` keeps the old inner faces and shells.

## Verified
- Release build; headless captures leaves, leaves_close, leaves_mid (lavapipe), saved under bushy-leaves/seethru_*.

## Not verified
- Not seen on a real GPU or at quality 3 on the PC.

## Next
- More fins per face at varied angles (reference: isolated bushy block poking out on all sides).

## Follow-up (clumped holes)
- Nate: the faces still were not see-through. Near holes 0.30 -> 0.45 and grouped into ~3x3 texel clumps on dense
  faces, so a gap is big enough to look past the next leaf face. Captures: bushy-leaves/clumpholes_*.

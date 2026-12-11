# Leaf-range trim per chunk (11 Dec 2026)

## Made
- Leaf range order is now faces, cards, inner planes (mesh.rs). Ranges/Record carry `far` and `mid` counts.
- gpu_cull.wgsl picks the count per chunk by box distance to the eye: >49 faces only, 29-49 faces+cards, nearer all.
  Params gains the eye (112 bytes). Toggle TERRANE_LEAF_TRIM=0. CPU-cull path (Metal) unchanged: draws everything.

## Verified
- Headless Fancy (XDG settings leaf_quality=3): trim on vs off pixel-identical on leaves_close/30/80; forcing
  CARD_RANGE=2 changes pixels, so the trim runs on lavapipe. terrane_app lib tests pass.

## Not verified
- PC bench (expect tris to drop; this is the first leaf pass that cuts submitted vertices).

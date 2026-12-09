# Village fountain (9 Dec 2026)

## Made
- The plaza's cairn is now a fountain: round marble-kerbed basin with water, a cairn-stone pedestal, an upper bowl with water and a spire with the landmark lantern on top (`cairn()` in village.rs). Nate's pin on the centre (9 Dec).

## Verified
- `cargo test -p orvale_core` passes (spawn view still clear at every LOD).
- Headless captures (lavapipe, seed 7): /mnt/project-files/village-overhaul/v7/.

## Not verified
- Not benched (a cheap per-cell function, like the one it replaces). Not seen on a GPU. Water is static blocks, no flowing animation.

## Next
- Biome leaves, market stand, stray log structures, path-to-marble transition.

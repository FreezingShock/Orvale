# 2026-12-05: leaves as volumetric bushes (prototype, headless)

## Made
- `shader.wgsl`: `fs_leaf` takes kinds 5 (volumetric outer face) and 6 (volumetric inner face) inside `VOL_NEAR` (56
  blocks). Each leaf block is a 4x4x4 voxel cloud (a quarter block per voxel), walked by a DDA inside the block
  (`leaf_march`, at most 13 steps). Fill falls to zero at the cube edges, so the outline is a rounded ball inside the
  block (the close-up fix). The hit point writes `frag_depth`. Past `VOL_NEAR` the kinds fall back to the texel holes.
- `mesh.rs`: volume flag at lod 0 and quality 2 and up. Shells (kinds 3/4) only at quality 3.
- `worker.rs`: inner leaf faces on from quality 2 (was 3).
- `capture.rs`: presets `leaves_mid`, `leaves_far`, `leaves_into`, `leaves_edge`, `leaves_under` (seed 7).
- Plan: `docs/plans/leaves-bushiness.md` (PR #326, merged).

## Verified
- `cargo build --release -p orvale_game --locked` builds (Linux).
- Headless renders under xvfb-run with lavapipe (software Vulkan), 1280x720, seed 7: the six leaf presets rendered.
- A magenta debug build showed the volume path covers every leaf clump, so the square maple clumps were not a
  non-leaf block. A debug build coloured entry-face hits and deeper hits separately: from under the canopy, the
  square slabs are stacked blocks showing each other through holes, not a missed branch of the march.
- A Python port of the fill and the DDA was used to check the logic; its hit rate did not match the GPU picture,
  so the port is not a reliable predictor of density.

## Not verified
- Not seen on any GPU. Frame time, `frag_depth` cost and overdraw of stacked clouds are unmeasured.
- `leaves_into`, `leaves_under` and `leaves_edge` did not frame a canopy 2 to 4 blocks away. The positions were
  guessed from the scout views. Re-place them with a scout pass before using them as the close-up record.
- Under-canopy view still reads as square block edges where clouds stack. The fix is not in this change.
- Core bench (`terrane_core`) not re-run: core is untouched, so core quads are unchanged. App-side vertex counts
  (shells gone at quality 2, inner faces on) are not measured.

## Next
- Scout the three close-up poses against a real canopy, then re-render.
- Fix the under-canopy square edges (idea: sparser voxels on the cube faces, or a per-block offset).
- Bench the vertex count and frame time on the PC GPU before default quality stays at 2.

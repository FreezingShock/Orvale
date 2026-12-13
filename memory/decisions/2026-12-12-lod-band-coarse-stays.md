# LOD band: the coarse copy stays, pushed back in depth

Status: Decided (12 Dec 2026, thread "Fix LOD seams and see-through ground"; roadmap step 2, Nate 10 Dec). Needs a PC GPU check.

## Why
`seamscan` (new bin in terrane_core) rasterises the real meshes on the CPU with the shader's ordered dither and counts
downward rays that find no ground. Seed 7, 40 blocks up: 123 to 253 missing pixels per frame (about 0.2%), in rows at the
ring bands. Cause: in a band both copies dropped by the dither threshold. Where the coarse top stands above the fine top, a
ray lost the coarse copy first, then the fine copy behind it, and saw the sky or far ground. Any scheme that splits one
fragment by one threshold has this hole, so the fix is to stop dropping the coarse copy.

## What changed
- `lod::keep` / `ring_keep` (shader.wgsl): the coarse copy yields only when the finer ring is a whole coarse chunk deep
  (`inset >= size`). The fine copy still fades out across the band with the same threshold, so the look of the fade stays.
- `vs_main` pushes a chunk back along its view ray by `COARSE_PUSH` (0.2%) per level, so where both copies are drawn the
  fine one wins the depth test and coplanar ground does not z-fight. Screen position does not move.
- Tests that said "exactly one copy" now say "at least one, at most three" (a point can sit in two bands at once).
- Water (`water.wgsl`) and leaves (`leaf_ring_keep`) are unchanged.

## How to apply
Do not go back to dropping the coarse copy by threshold. Check any change to bands, ring sizes or `keep` with
`cargo run --release -p terrane_core --bin seamscan -- 7 2026 1` (`SEAMSCAN_LEGACY=1` scans the old rule). The scan is
ground only, camera 40 blocks up, no water, no leaves.

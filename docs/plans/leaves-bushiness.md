# Plan: leaves as real volumetric bushes

Status: Planned (5 Dec 2026). Written by the leaves thread for the next session. No code in this PR.

Nathan's ask (5 Dec): tree leaves should read as bushy volume, not flat panels stuck to each block face. Optimise at every
step, add culling, and keep it fast for whole forests. Reference looks are for technique only; no assets are copied.

## Where things stand on main (11e706c)

- Leaves are full block faces in the leaf pass (`fs_leaf`, `crates/terrane_app/src/shader.wgsl`). Holes are a
  procedural mask per texel (`leaf_texels`, `HOLES_*`), with texel size doubling by distance.
- Quality 2 ("Balanced", default) adds one **bushy shell** per outer leaf face: a quad pushed 0.3 blocks out and
  widened 0.3 each side (`SHELL_OUT`, `SHELL_GROW` in `mesh.rs`). Quality 3 adds a second, sparser shell and
  inner faces. The shells are the flat panels Nathan dislikes.
- Inner leaf faces (leaf to leaf) exist only at quality 3, and only the first two layers (`mesh_padded_opts`).
- Bench, seed 7, whole view (session 30 Nov, container): quads about 1.30M at Balanced, 1.57M at Fancy, 1.05M with no
  leaves. These numbers predate today's main and must be re-measured before any comparison.

## What the prototype showed (not merged, in /mnt/project-files/leaves/prototype-volumetric-leaves.patch)

A working prototype on the feature branch, built in release, captured headless under Xvfb with lavapipe:

- Shader: kinds 5 (volumetric outer) and 6 (volumetric inner). Each leaf block is a 4x4x4 voxel cloud (a quarter block
  per voxel). The eye ray enters the block at its face and walks the voxels with a DDA, at most 13 steps, staying inside
  the block. Fill is high at the block centre and falls off to the corners, with 2x2x2 clumps. The hit point writes
  `frag_depth`, so stacked clouds sort correctly. Beyond 56 blocks the kinds fall back to the old texel holes.
- Mesh: the volume flag is on at lod 0 and quality 2 and up. Shells move to quality 3 only. Worker switches the inner
  faces on at quality 2.
- Captures (`leaves_mid`, `leaves_far` and `leaves_close`, seed 7, autumn): the mid view reads as bushy canopy, with
  ragged edges and no panels. The close view still shows cube-like clumps on the maple, so the block-bounded silhouette
  is the weak point.
- Not measured: frame time on any GPU, and quad counts on the new mesh.

## Design decisions to carry forward

1. **Volume inside the block, not outside it.** The cloud never leaves its block's cube. This keeps every leaf block
   independent (no neighbour data in the shader, so the load-order rule holds) and keeps the chunk mesh unchanged in
   layout. Cost: the silhouette stays inside block bounds. The fix for the cube look is in step 3.
2. **Keep leaf-to-leaf faces.** A hole in one block must show the block behind it, so inner faces are drawn, but only
   the first two layers (unchanged rule). Deeper canopy is hidden by the first two layers.
3. **Round the silhouette at the block edge.** Current fill falls off too slowly at the edges, so the corners of each
   block stay square. Try a tighter falloff (`smoothstep(0.30, 1.45, r)` to a steeper ramp), and a per-clump offset
   that moves the cloud up to 0.25 block across the cube edge. Decide by captures, not by numbers.
4. **Distance.** Volume to 56 blocks (`VOL_NEAR`), texel holes beyond. Tune with the mid and far captures. Past 110
   blocks the far canopy stays the texel holes, as now, so `far_levels_draw_the_near_canopy` still holds.
5. **Shadows stay solid.** The shadow map draws opaque and outer leaves as solid (unchanged). A cloud's self-shadowing
   is a follow-up.
6. **Seasons.** Leaves keep their season mode through `shade` (oak and birch only). The cloud tint comes from the
   voxel's own hash, so the recolour still matches the ground (the one-colour-per-biome rule).

## Culling and cost (the requirement, step by step)

- Already free: faces hidden by solid blocks are not emitted (core mesher). Leaf faces that touch leaves are kept on
  purpose (decision 2), so culling there is by depth, not by face count.
- Distance: volume only inside `VOL_NEAR`; inner faces dropped past 70 blocks; shells past 110 (quality 3 only).
- Count: expect quads to fall at Balanced (shells gone) and rise a little (inner faces at quality 2). Report both.
- Fragment cost: a DDA of up to 13 steps per fragment, plus stacked clouds (overdraw). `frag_depth` turns off early
  depth test for the leaf pass; the leaf pass already discards, so it should not get slower, but the PC must check it.
- Keep a quality setting as the escape hatch: Fast (1) stays the texel path; Balanced (2) the volume; Fancy (3) volume
  plus shells. If the volume is too slow on a laptop, drop the default to Fast there.

## Bench targets

Measure, do not guess. Write the core count, seed, and whether measured or read, next to every number (PITFALLS).

| Measure | How | Target |
| --- | --- | --- |
| Whole-view quads by quality | `cargo run --release -p terrane_core --bin bench -- 7` (prints quads by leaf quality) | Balanced no more than Fancy; report vs main |
| Mesh rate | `bench` mesh_seams chunks/s, same machine, before and after | within 5% of main |
| Load | `parbench 7 1,2,4,8,16,22` on the PC and the Linux box (note the box is 4 cores) | no regression at 22 threads on the PC |
| GPU frame time | `TERRANE_CAPTURE_HOLD=2` with `TERRANE_FRAME_LOG_SETTLED=1` in a dense forest, PC and Mac | at or below main at the same view; the open question is overdraw, not triangles |
| Captures | the three presets below, viewed on the PC GPU | canopies bushy at all three distances, no panels |

## Capture presets (already in the prototype; re-add with the code)

- `leaves_close`: (-214, 76, 82), yaw 0.0, pitch -0.05 (existing).
- `leaves_mid`: (-170, 88, 50), yaw 0.45, pitch -0.12 (new). Volume band.
- `leaves_far`: (-110, 104, 10), yaw 0.45, pitch -0.18 (new). Texel band past 56 blocks.
Run with `TERRANE_CAPTURE='preset:leaves_close,leaves_mid,leaves_far'`, `TERRANE_CAPTURE_SIZE=1280x720`, under
`xvfb-run -a` on Linux. These are software renders and do not show GPU-only bugs.

## Files to touch

- `crates/terrane_app/src/shader.wgsl`: `fs_leaf` (kinds 5 and 6), new `leaf_march`, `leaf_voxel_on`, `FragOut`.
- `crates/terrane_app/src/mesh.rs`: `LEAF_VOLUME`, `LEAF_VOLUME_INNER`, the `volume` and `shells` flags in `expand`.
- `crates/terrane_app/src/worker.rs`: inner faces on at quality 2 (two lines).
- `crates/terrane_app/src/capture.rs`: the two new presets.
- `crates/orvale_game/src/menu/options.rs`: labels only if the names change (today "Balanced", "Fancy").
- `docs/game/TREES.md` and `docs/game/FOLIAGE.md`: update the leaf paragraphs when the work lands.
- Not touched: `terrane_core` (the mesher already gives the faces), so the boundary guard is unaffected.

## Step order

1. Apply the prototype patch on a fresh `origin/main`. Check `git diff --stat` matches the files above.
2. `cargo test --release -p terrane_core` and `cargo build --release -p orvale_game -p orvale_launcher --locked`. Fix
   any WGSL error at pipeline creation (naga errors show on first frame; the capture run is the check).
3. Run `bench` for quads and mesh rate, before and after, same seed. Write the numbers into the session log.
4. Tighten the silhouette (decision 3) and re-capture `leaves_close`. Stop when the close view has no square corners.
5. Run the three presets headless. View each PNG yourself; say what you saw.
6. Add the decision file (`memory/decisions/`, Status: Decided after the PC check, or Planned) and the session log.
7. Open the PR ready with squash auto-merge. Hand back to the coordinator: the PC runs the three presets and a dense
   forest frame-time check, and Nathan judges the look. Until that check, say "not seen on GPU".

## Risks

- `frag_depth` may cost more on weaker GPUs than the bench shows. Mitigation: quality 2 can be set lower per machine.
- Overdraw in dense canopy: five stacked clouds per pixel. Mitigation: inner layers already capped at two.
- Block-bounded clouds may still look blocky at close range. Mitigation: step 4 above, then re-judge on the PC.
- Chunk seams: a block's cloud is a pure function of world voxels, so seams should not show. Check it at a chunk edge
  in a capture (not yet done).

## Open

- Nathan has not yet judged the prototype on the PC GPU.
- Whether the first two inner layers are enough depth at close range (the close capture suggests yes, but check).

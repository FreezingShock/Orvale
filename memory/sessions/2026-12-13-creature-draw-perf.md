# Creature, entity and particle perf audit (13 Dec 2026)

## Made
- Benches (ignored tests): `creature_bench` in orvale_core creatures/tests.rs (AI update, natural night and the
  48 hard cap) and `crowd_bench` in orvale_game/tests (crowd draw of 48 real creature rigs, near and far LOD).
- `actor::push_figure`: the six face normals are transformed and normalised once per part, not per vertex, and each
  vertex's LIT/GLOW kind is fixed when the model is built (no `glow.contains` per vertex per frame). Same values
  bit for bit (test `a_posed_figure_matches_per_vertex_skinning`). `Model::glow` removed (unused now).

## Verified (and how)
- Cloud box, 4 cores, release, 3 runs each. Crowd draw, 48 figures: near 1.83-2.40 -> 1.13-1.36 ms/frame
  (~1.7x), far 1.10-1.19 -> 0.61-0.66 ms/frame (~1.8x). 225,984 verts near, unchanged.
- Creature AI update: 1.85 us/frame for 15 natural creatures, 6.45 us/frame at the 48 cap. Not a cost; left alone.
- Particles (from #1048 bench): step ~0.003 ms, draw ~0.07 ms for 600. Not a cost.
- terrane_app lib tests and the boundary guard pass.

## Not verified
- No PC or GPU run. Frame time in game not measured.

## Limit and Next
- 10x on the crowd draw is not reachable on the CPU: the floor is writing ~7.2 MB of vertices (226k x 32 B) and
  uploading them every frame. The 10x path is GPU skinning: upload each model's mesh once, send 48 joint-matrix sets
  per frame (~30 KB) and skin in actor.wgsl. Also non-indexed (6 verts/quad); indexed quads would cut a third.

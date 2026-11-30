# Water at level seams: pad an open face with its neighbour's water (Decided)

When a chunk's side face is open (the neighbour is drawn at another level, so it is not in the mesh), the
mesher used to pad that face with air. Water running on past the seam then had a wall at the edge, which
showed as vertical streaks on the shore.

Decided: `World::padded` pads an open side face from the neighbour's coarse columns (`gen.columns`), using the
same water rule as `gen::build`, and only when this chunk's own edge holds water. No neighbour chunk is
generated for this. Top and bottom open faces stay open, so a surface is never hidden by a pad.

Measured: at camera (250, 60, 100), false shore walls went from 7,067 to 0, and the total side-wall count
stayed about the same. Cost: the pad adds generator work at every open water edge. On the bench, the branch is
10.5 s against 5.4 s for current `origin/main` (single runs). See `memory/sessions/2026-11-30-far-water-coarse-low.md`.

Test: `crates/terrane_core/tests/water_seams.rs`.

# Worldgen beauty pass, 12 Dec 2026

Scope: seeds 7, 1 and 2026. Top-down maps (`worldmap`, 4096 blocks wide) and six software-GPU captures (lavapipe, Autumn day 1, 8:30).
Shots: `/mnt/project-files/worldgen-audit/`. Not seen on a real GPU. Seam scan (`seamscan`) was started but did not finish in 8 minutes on the 4-core cloud box, so there is no hole count in this pass. Water, river and coast findings belong to the thread "Generate realistic rivers, watersheds and coasts" and are only listed here.

No floating blocks, holes or biome-blend spill showed in the six shots. No code was changed.

| Rank | Finding | Where | Kind | Proposed fix |
| --- | --- | --- | --- | --- |
| 1 | Desert is noisy and scruffy: single-block steps, speckled light and dark sand, and 1-wide dark stone slivers standing in the slopes that read like glitches. | `s7_desert_west`, `s1_desert_forest` | Look change | Smooth desert relief (fewer small steps) and keep exposed rock off 1-wide columns (needs a minimum rock patch size). |
| 2 | Wide flat desert terraces show "contour lines" of one-block steps over a large bare sand plain with nothing on it. | `s7_craterlake` | Look change | Add rock outcrops, dry shrubs and dunes to break the plain; or widen the step height. |
| 3 | Seed 7 has a roughly 400-block sand ring around a lake, so a desert shore reads as one huge beach. | map seed 7, x 750 z -90 | Look change | Narrow the ring where the sand is next to open water; blend to dry grass. |
| 4 | Seed 2026 spawn plaza sits at ground 188 on a mountain shoulder (sea level is 47), with a steep slope falling off right beside the plaza. Pretty view, but the first minutes are a cliff walk. | `s2026_spawn_aerial` | Design call | Keep (a spawn view is a feature) or limit spawn height to about 120 and pick the nearest lower flat. |
| 5 | Snow and mountain tops are speckled with brown dirt blocks, which reads as dirty snow. | `s2026_spawn_aerial`, top left | Look change | Cover with snow where the surface is snow biome, keep dirt only on steep sides. |
| 6 | Seed 1 Obelisk lands at ground 170 and seed 2026 Obelisk at 152 (above the tree line). | worldmap landmarks | Design call | Fine if wanted as a peak landmark. |
| 7 | Water (not edited here): sea is a plain blue sheet with a long flat shelf, and river mouths still end in round lakes in places. | `s1_coast_north`, maps | Water | Sent to the rivers thread. |

Not covered: villages and path joins on seeds 1 and 7, forest edges, caves, night, weather. A second pass should add ground shots for those and run the seam scan with a smaller radius.

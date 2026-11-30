# Reference dissection

The reference is plain flat-colored cubes. There are no textures in any frame. The look comes
from lighting, fog and palette. I could not identify the game's engine or language, so the
"how" column is the standard technique that produces the same result, not a claim about how
its developer did it.

## The two voxel scales

- **Blocks**: terrain and trees. One flat color each. The player is roughly 2.5 blocks tall.
- **Fine voxels**: about a tenth of a block. Reeds, flowers, grass tufts, fences, crops,
  critters and the player. These are separate models placed on the world and free to rotate.

Terrain is never made of fine voxels. Shadows, however, are quantized on a grid close to the
fine-voxel size, which is why shadow edges look much finer than the terrain.

## System by system

| System | What to look at | Best scenes | Technique |
| --- | --- | --- | --- |
| Terrain | Heights step one block at a time, so gentle slopes read as contour terraces. Steep faces switch to stone. | A/01, A/05, A/06, B/01 | Chunked voxel grid, greedy-meshed, material chosen by height and slope |
| Trees | Pines are stacked square tiers. Deciduous canopies are rounded blobs in two leaf tones. Autumn swaps the palette. Palms lean. | A/02, A/04, A/06, A/09 | Generated into the grid, or stamped from model files |
| Props | Thin upright reeds on sand, flowers with a stem and a head, grass tufts, fence rails, crop rows | A/12, B/02, B/12, B/13 | Fine-voxel models drawn with instancing |
| Critters | Each is 5 to 10 rigid pieces. Turtle slides head and legs into the shell. Cat loafs and sleeps. Penguin waddles by rocking the whole body. Lizard flicks a one-voxel tongue. | B/02 to B/14 | One mesh per part, one matrix per part, no skinning |
| Player | Big voxel hair, separate hands and feet with no arms or legs drawn between | A/01, A/04, A/12 | Same rigid-part approach, floating extremities |
| Shadows | Hard, stair-stepped on a fine world-locked grid, on ground and on critters. Long at sunset. | B/06, B/07, B/11, A/06 | Shadow map sampled at a world position snapped to a sub-block cell |
| Face shading | Top, side and front faces are three distinct tones. Shade is blue-purple, never black. | A/01, A/07, B/05 | Sun by face direction plus sky-tinted ambient |
| Ground variation | Faint per-block brightness checkering on sand and stone | B/05, B/06 | Per-block hash tint in the shader |
| Fog and distance | Far forest and mountains fade to flat silhouettes in the sky's own color. Orange near the setting sun. | A/01, A/02, A/07, A/12 | Distance fog colored by the sky gradient toward the horizon |
| Sky | Smooth gradient, soft sun glow, no visible sun disc edge | A/01, A/07 | Full-screen gradient plus glow term |
| Clouds | Clusters of big translucent boxes that brighten where they overlap | A/02, A/06, A/12 | Instanced cubes, alpha blended, no depth write |
| Water | Flat sheet slightly below block top. White foam lines along shores and around objects. Blocky caustics. Sun glitter. Seabed terraces visible. Flow streaks in the river. | A/02, A/03, A/08, A/12 | One surface shaded from depth to the seabed |
| Rain | Long tilted white streaks, grey sky, short view distance, ripple rings on the ground | A/04, A/09, A/10, A/11 | Camera-following instanced streaks plus a weather preset |
| Particles and UI | Bursts of tiny cubes on hits, floating "STUNNED" text, six dark hotbar slots | B/01 | Instanced cubes with gravity, camera-facing text |
| Built structures | Stone stairs, lantern, wooden screen, fence | B/03, B/04, B/05, B/12 | Authored stamps placed into the world |

## Not seen

The water wheel and any other moving machinery, interiors, caves, night, snow falling,
menus. The two missing clips may cover some of these.

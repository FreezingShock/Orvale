# Look and rendering

Read when you touch shaders, light, sky, water, glass, meshes or models. Rules for every change are in `CLAUDE.md`.

## How to work here

- Sunset palette, blue-purple shade, no image textures. Code map: `docs/kb/rendering/`.
- Check a lighting change at night beside a lantern as well as by day; then queue a PC look.

## Pitfalls

- **Sky, light and fog live once, in `atmosphere.wgsl`.** `with_atmosphere!` puts it in front of `shader.wgsl`, `water.wgsl` and the actor shader. Do not add a `Globals` struct or a `sky()` to those files again. `shadow()` still exists twice (shader.wgsl and water.wgsl).
- **`g.sun` is the light, not the sun.** By night it points at the moon, and it never drops below 0.14. The true sun is `g.sky_sun`.
- **Shade is blue-purple, never black.** Fog fades into the sky's own color, not grey.
- **No image textures.** Block faces are pixel patterns made in `shader.wgsl` (`surface`) from the world position and the
  art table (`docs/game/BLOCK_ART.md`). Do not add image files or a texture atlas.
- **A block vertex's colour bytes are not always a colour.** Green's low bit clear means red is the block id (art mode);
  set means the bytes are the colour (biome-blended grass, leaf cards). Write vertex colours through `mesh::tinted` or
  `mesh::by_id`, never raw, or the shader reads a colour as an id.
- **Water is stored as an ordinary block.** The renderer must draw it in its own translucent pass.
- **Per-voxel brightness jitter stops greedy merging.** `Canvas::done` gives most voxels their own brightness, so
  neighbouring faces rarely share a colour and `mesh_greedy` saves only about 7% on sprites. If merging matters more
  than the jitter, change the jitter (per face or per region) rather than expecting the mesher to fix it.
- **A hard shadow edge on the spawn centre line is not a shader fault.** The house east of the plaza throws its eave shadow onto x = 0 at the low sun angle. Check which casters cover the spot (disable shadow, then drop a chunk's quads) before changing `shadow()`. See `memory/sessions/archive/2026-12-03-plaza-seam.md`.
- **Lantern light and occlusion were judged on a software renderer.** The lantern pools and the AO creases look
  right in lavapipe captures; the PC GPU is the real check.
- **Greedy-merged faces hide baked light.** A merged floor carries light only at its four corners, so the first baked
  pools (17 Dec) did not show at all on the lab's cobble. `mesh::split_lit` splits merged faces where the light varies;
  any new per-vertex value that changes across a face needs the same.
- **Glass renders, but nothing places it yet.** The glass pass (#149) draws the village's dark-house windows and
  build slot 2. A glass view with nothing in it looks like a broken renderer. Check the preset has glass first.
- **Blend class change silently changes the colour.** Olive ground was a fixed-colour block; making it grass moved it into the blended path, so desert patches turned green at the meadow edge and grew plants. Only a pixel check showed it. Instead: Before retiring or re-classing a block, list where its colour comes from (is_blended in terrane_app/src/ground_color.rs, or the art table) and probe the columns and pixels before and after. A column probe in a Rust test is cheap.
- **A moving copy of a block lit as a figure.** The door swing drew its voxels with the figure lighting (per-pixel sun shadow, rim light), so it flashed brighter than the prop-layer door it replaced; the real-GPU look was only checked from stills. Instead: Light a block's moving picture like the layer that draws it at rest (actor kind PROP in actor.wgsl reads shadow and lamps at the cell centre), and compare a mid-turn still on a real GPU.
- **Mixed-size pieces get a rim at every seam.** A block drop is several boards of mixed sizes. open_faces returned every face open, so each board drew its own rim band at the internal seams. The lines showed on the PC GPU run and headless. Found by colouring each face's rim differently in a debug build. Instead: Give a multi-piece model one shell when its pieces are not one size. Check the rim with a per-face colour debug capture before changing blend or alpha.
- **Test the ground blend on a stepped edge too.** A path one block off gravel got no fringe on the PC: it is a side face,
  and the side rule had cut non-grass spill from above. Keep side faces spilling from non-grass blocks above or below.
- **Compute every per-source word from its own source.** A grass tint computed only when the U source was grass gave a
  grass V source tint 0, which drew black (#963). A zero tint is a bug.
- **Keep the level of detail out of bytes other data shares.** Water once packed the level with the block light: far
  water read lantern-lit and took the wrong crossfade level. Give each field its own bits and test the decode.
- **Count vertices before designing a repeated model.** Solid 3D flower heads looked good but cost twice the old vertices and had to be redrawn (#1801). Instead: Set the old model's mean vertex count as a test first; for plants use crossed cards (flower_models.rs).
- **A flat card vanishes seen edge-on.** Side heads drawn on the two main crossed cards were single cards and thinned to a line (#1824). Instead: Give every bloom off the middle its own crossed card; look from eight yaws (spritesheet <dir> angles).

- **Never derive a grid lookup from an interpolated centre.** A swinging door read the shadow map at its cell's centre, a value that sits on a shadow-grid line and was passed per vertex; rounding differed per pixel, so it speckled and went dark against the standing door. Instead: Rebuild the point with floor() in the fragment shader and use the same offset as the standing shader (fine.wgsl centre, y + 0.2).
- **Particles fade within 2.2 blocks of the eye** (`NEAR_FADE`), so the first portal was see-through. Instead: draw solid things with `Frame::boxed` or `Frame::gateway`.
- **Compare skies over a meadow.** Sky pictures were up to 9 steps off screenshots taken at the origin: seed 7's origin has a biome tint (sky_look.rs), which looks like a colour bug. Instead: Shoot sky comparisons over a meadow (seed 7: x -300, z 900), where the tint is neutral, with TERRANE_BLOOM=0 and TERRANE_GODRAYS=off, in the middle of the frame (the vignette is part of the grade).
- **The sky's clock counts the hour twice.** sky_time.y already holds the fraction of the day, and weather() and aurora() add the hour again, so cloud cover and the aurora jump at midnight. Found reading the shader for the sky export; not fixed. Instead: Treat y + x/24 as the cloud clock when you hold clouds still, and fix the jump in its own PR with before and after captures.

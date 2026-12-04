# 2026-11-30: leaf cost cut and leaf quality setting (follow-up to S4)

Nathan's MacBook Air ran the bushy leaves at about 13 fps.

## Made
- `leaf_quality` setting (0 solid, 1 fast, 2 balanced = default, 3 fancy), in `orvale::settings`, the options menu
  ("Leaf quality" slider) and the settings file. Changing it in the menu re-meshes everything (`Cmd::Leaf`).
  - 1 Fast: holes and shaded pixels only, no shells, no inner faces.
  - 2 Balanced: adds one bushy shell on the finest ring.
  - 3 Fancy: adds inner leaf faces (first two layers) and the second shell.
- Shells are never made for downward-facing leaf faces (not seen).
- Shader: inner faces are dropped past 70 blocks and shells past 110, before any shading, cutting stacked-layer fill.
- `World::inner_leaves` switches the mesher's inner faces; `bench` prints quads by leaf quality.

## Measured (container bench, seed 7, whole view)
- Quads: fast 1,122,586, balanced 1,301,540, fancy 1,565,845 (the merged version was 1,684,518; main before the
  leaves 1,049,671). Default balanced is -23% quads against what merged and +24% against before the leaves.
- Captures (software Vulkan) of `leaves` and `leaves_close` at each quality: fancy and balanced look close up;
  fast keeps the pixels and holes, trunks show through the canopy.

## Not measured
- Frame time on any real GPU. This container has no GPU. Needs the Mac and PC to time fast/balanced/fancy in a dense
  forest. If balanced is still slow on the Mac, the remaining levers are the leaf texel size (`leaf_texels`) and
  the hole share (`HOLES_*`), and a quality 1 default on integrated GPUs.

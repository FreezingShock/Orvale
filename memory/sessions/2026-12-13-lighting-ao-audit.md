# 2026-12-13 Lighting and AO audit on new blocks

## Made
- Audit finding: blocks got ambient occlusion from the mesher, but stairs (shaped faces) and slabs were pinned to "fully open", and every model block drawn by the prop layer (trapdoors, signs, beds, doors, lanterns) had none. They read lit-flat next to walls and floors.
- Stairs: `ShapeFace::ao` (terrane_core mesh.rs `shaped_faces`) holds the cell face's four corner levels; `push_shape_face` blends them to each rectangle corner (`shape_level`). A face on the cell edge reads the layer outside it; a tread inside the cell reads the cell's own layer.
- Slabs: flat faces (top and bottom) take the same key; the cut top of a bottom slab reads its own layer. Sides stay open on purpose (cut at the half).
- Props: the mesher tags each model-block prop with the six cell sides that touch a solid block (`mesher::prop_tags`, `terrane_props::tag`). The sides ride in the instance's existing light float (2 * mask), so no new buffer. `fine.wgsl` turns them into per-vertex contact occlusion (`contact_ao`) and darkens ambient toward blue-purple like block faces, half as much on the sun term. Plants are untagged (tag 0), so they draw exactly as before.
- Toggles: `TERRANE_SHAPE_AO=0`, `TERRANE_PROP_AO=0`. Both also follow the smooth-lighting switch (`g.env.z`) in the shader.
- Tests: slab AO test (terrane_core), tag round-trip and light-float encoding (terrane_props).

## Verified (how)
- `cargo test --release -p terrane_core` (468 pass), `-p orvale_core` (1012 pass), `-p terrane_props`.
- Headless lavapipe captures, toggles off vs on, of stair_lab, door_lab (trapdoors, roof, signs, double door), bed_lab, lantern_lab, terrain_lab. Sheets (top off, bottom on) in /mnt/project-files/lighting-ao/.

## Not verified
- Real GPU, Mac, Windows. No timed bench: the mesher work is a handful of reads per shaped face, slab face and model-block prop, and there is no per-fragment cost; the shader adds six loop steps per vertex only for tagged props.
- Stairs next to the floor now darken at their lower corners like block faces do; Nate should judge whether that is too strong.
- Walls (not built yet), carpets (petals, litter) and moss were not changed: carpets are thin layers drawn by the prop layer and need their own look pass once walls land.
- Lanterns: contact AO applies to wall-mounted ones; no other lantern change.

## Next
- GPU look check on the PC (stairs, trapdoors under a roof, bed in a corner).
- Stone walls should join the same AO rules when built.

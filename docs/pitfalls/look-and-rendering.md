# Pitfalls: look, rendering, menus, captures

Read when you touch shaders, sky, shadows, glass, water, menus, HUD looks or capture presets. The always-read rules are
in `PITFALLS.md`. How the code works: `docs/kb/rendering/` and `docs/kb/app/`.

## Shaders and light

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

## Menus and panels

- **egui fades an Area in over its first frames.** A capture taken straight after a panel opens shows it faded (the Pack looked faded on the PC). Set `.fade_in(false)` on a panel that opens and closes with a key, as the Pack and the crafting window do.
- **Glass draws after the world, and egui draws after glass.** A figure inside a clear glass cutout is blurred if it is drawn in the world. Draw it with `Frame::preview_figure` (a pass after the glass) so it stays sharp.
- **A panel drawn into a reserved paint slot can vanish.** The title screen's button panel (`look::panel_frame`,
  which sets a slot after its content) never appeared in the capture, while the pause panel in an `Area` did. Use
  `look::panel_box` (a known size, shapes painted first) for a panel whose size you can compute, and keep the slot
  version for panels whose size is only known after their content.
- **UI mockups said FARCAIRN** until the Orvale look rename (30 Nov 2026). Retitled; check any new mockup for the old name.
- **Glass renders, but nothing places it yet.** The glass pass (#149) draws the village's dark-house windows and
  build slot 2. A glass view with nothing in it looks like a broken renderer. Check the preset has glass first.

## Captures and what they prove

- **GPU-only bugs need the PC.** The LOD crossfade (#142) passed every headless capture, then broke the plaza views
  on the PC's GPU only. It was reverted in #145. Its re-land (open draft #148) must be checked on the PC before merge.
- **Headless captures are not the PC's look.** Software Vulkan (lavapipe) draws the right shapes, but the
  brightness, the transparency and the timing can differ. Say "seen on lavapipe" in the PR, not "seen running".
- **Capture poses move the world.** A pose moves the camera and streams chunks, so a frame log taken right after a
  pose includes loading. Use `TERRANE_FRAME_LOG_SETTLED=1`, which waits for a quiet window. For a timing run, add
  `TERRANE_CAPTURE_HOLD=<seconds>` (#163): it holds each pose without a resync, so the settle gate can fire.
- **Each capture pose starts from the default game mode (#143).** Before that, one preset's mode change leaked into
  the next shot.
- **The title camera is not the player's eye (#159).** It stands above the plaza cairn and turns slowly in place. A
  capture pins the yaw with `TERRANE_TITLE_YAW` (degrees) so two runs match.
- **Check the `+` on the build label before blaming main.** The version label reads `<hash>+` when the tree had local
  edits (`crates/orvale_shell/build.rs`). The title-panorama report (6 Dec) came from a `ce5682a+` build; clean main did not
  show it headless. Use `title_yaw_<deg>+title` presets (0, 90, 180, 270) to check every side of the panorama in one run.
- **Compare captures against a baseline built from the same commit.** On 4 Dec an older binary made a pale ribbon
  across the meadow and a dither over the water and far hill look new. Both were already on main (b5250f9, and
  the same frames from #237). Build the baseline from the same commit, then judge. The rendering thread owns the
  ribbon and the dither. Both were seen only on llvmpipe under Xvfb, so check the PC before calling either a bug.

- **Area background takes clicks and lifts the layer.** A full-size egui Area is clickable on its empty background. A click there moved the Pack above the Hearthbook, which then stopped taking clicks. Instead: Set .interactable(false) on a background Area whose children have their own widgets, and test the click on empty space.

- **Capture camera inside the scene it shoots.** The first log_natural pose sat inside a tree canopy, and the first log_axis pose stood in the next lab row, so the shot showed leaves or a neighbour row and not the block. Instead: Place capture poses by checking the scene around the target: at least one block of clearance from the lab rows, and aim at the centre of the target block (cell + 0.5).
- **Held tool facing needs a side-by-side.** The held hoe faced the wrong way, which was only seen in the first-person and third-person captures, not in the icons. Instead: Render the axe hold in the same run and compare the two side by side before merging. Use a software render only as a first check.
- **Measure and draw a label in the same font.** The health bar value was measured in the number face but drawn in Spectral, so the label's width and its paint did not match. Caught by eye in the 3x capture, not by a test. Instead: Measure and paint with one font call (look::number_font / paint_digits). Check the 3x crop of every label you touch.

- **Blend class change silently changes the colour.** Olive ground was a fixed-colour block; making it grass moved it into the blended path, so desert patches turned green at the meadow edge and grew plants. Only a pixel check showed it. Instead: Before retiring or re-classing a block, list where its colour comes from (is_blended in terrane_app/src/ground_color.rs, or the art table) and probe the columns and pixels before and after. A column probe in a Rust test is cheap.

- **Pixel masks with a luminance threshold hide tint shifts.** A 25-level luminance threshold showed no change in a meadow patch whose red channel moved by about 35 at spots; the mean abs diff over the box was red +7. Judging by eye and by threshold gave different answers. Instead: For a colour change, report the mean absolute difference over a fixed box, per channel, and check the per-channel numbers before calling it clean or dull. Software renders only show the colour trend.

- **Side bar anchored to the screen centre fell off-screen.** Placing the beside-hotbar bar centred on the hotbar's middle put its bottom 18 px below a 720 px screen. Unit tests passed; only the capture showed it. Instead: Anchor a side element to a screen edge it hangs from (here the hotbar's bottom), and assert it is inside the screen in a unit test.

- **Capture run exits 101 after its last shot.** capture.rs current() indexes past the last pose once the list is done, so every run saves its PNGs and then panics with exit 101 (seen 8 Dec, seed 7 run). Instead: Read the captures and treat a 101 after 'saved' as a capture-only exit, or fix the index guard in capture.rs.

- **Shared row helper trusted each caller's label offset.** Hearthbook passed a label x 26 pt from the row's edge, under a 28 pt icon box, so the label sat under the icon. Each caller set its own offset, and none checked it. Checked by a headless capture, not a unit test. Instead: Let the shared helper enforce the minimum gap (stat_row now clamps the label to ICON_BOX + ICON_GAP). Check a shared row with a capture of a real hover card, since the unit tests do not reach the layout.
- **glam 0.34 moved the matrix helpers and does not normalise look-to.** Bumping glam from 0.29 to 0.34 broke Mat4::perspective_rh, orthographic_rh, look_at_rh and look_to_rh. The new look_to_mat4 takes a direction that is not normalised, so a non-unit view direction gives a skewed camera (max element diff 0.2 in a check). The new perspective and orthographic are the same numbers as before (diff 1.2e-7). Instead: Call glam::camera::rh::proj::directx (depth 0 to 1, what wgpu needs) and glam::camera::rh::view. Pass dir.normalize() to look_to_mat4. Compare old and new matrices in a scratch crate before you merge.
- **Repro needs the exact item.** A close-up capture of the sample drops had no plank in it, so it could not reproduce a streak on a dropped plank. Nate's object was not in the preset. Instead: Before debugging a visual report, check that the preset draws the exact item. Add it to the preset (hud_drops_plank does this). Headless shows the lines, but only a PC GPU check confirms the look.
- **A moving copy of a block lit as a figure.** The door swing drew its voxels with the figure lighting (per-pixel sun shadow, rim light), so it flashed brighter than the prop-layer door it replaced; the real-GPU look was only checked from stills. Instead: Light a block's moving picture like the layer that draws it at rest (actor kind PROP in actor.wgsl reads shadow and lamps at the cell centre), and compare a mid-turn still on a real GPU.
- **egui texture changes must reach the renderer, even on a frame that is not drawn.** `Ui::run` took the frame's texture delta, and `draw` returns before `paint` when the surface cannot be acquired (macOS, first frames). The next `run` overwrote it, so the full font upload was lost and a later partial update failed with "Tried to update a texture that has not been allocated yet". Dropping an unapplied `TexturesDelta` also panics in debug builds (epaint). Instead: Keep the texture changes in a queue on the layer until `paint` applies them (`terrane_ui` `carry`, test `unpainted_frames_keep_the_first_texture_upload`). Never clear the pending delta to hide a frame.

- **Hearthbook stacked header takes one chip.** The Calendar page passed both header chips (Season, Time) to the stacked header; at 1280x720 the wide Season chip overlapped the page icon and, in the one-line header, covered the title (headless capture, 10 Dec). Instead: Pass at most one short chip to a Hearthbook header, and put anything wider in the page body. A stacked header leaves about 134 pt of body at 1280x720 (HEAD_STACK_H 70, FOOT_H 46), so size custom pages to that.

- **Headless frames are 500 to 900 ms, so a frame graph looks saturated.** The debug plate's graph and lows in lavapipe captures show only red hitch bars, so colours and scale cannot be judged. Instead: Look-check graph colours once with synthetic frame times in an uncommitted patch, say so, and leave the real judgment to the PC.

- **Font change broke a fixed label band.** Raising Hearthbook labels from 11 px to 14 px made the names overlap: the name band is a fixed 13 px tall and the tiles are about 75 px apart, and the layout test did not cover widths. Instead: Before changing a label's size, grep its fixed heights and widths (LABEL_H, pitch) and capture the screen. A taller band failed the layout test at 262 px; shorter names fixed it.

- **Pixel diff of two captures of one build.** Two captures of the same build differed over the whole panel (animation phase), so a before/after pixel diff could not show a small text change. Instead: Compare captures by eye, or freeze the animation clock before diffing. Say in the PR that the diff is inconclusive.

- **Measure which setting costs before you tier presets.** The first graphics presets guessed that render distance and leaf quality drove cost; PC runs showed Medium and High within 6%, and a one-at-a-time bisect found clouds (about 18%) and leaf quality were the real levers. Instead: Bisect each candidate setting alone on the target GPU first, then build the tiers. A still-pose benchmark also cannot see streaming or memory cost of a long view, so check load separately.

- **Glass layer opacity does not fade the blur.** A menu layer's opacity faded only the panel tint, so opening the Hearthbook from play showed the world blurred at full strength while the panel was still faint: a gray layer over it. Fixed in #551 by a per-panel fade in glass.rs, glass.wgsl and menu/liquid.rs (headless only; GPU look not yet checked). Instead: Give every glass panel a fade that the shader applies to the whole output. Do not fade only the tint.
- **Mixed-size pieces get a rim at every seam.** A block drop is several boards of mixed sizes. open_faces returned every face open, so each board drew its own rim band at the internal seams. The lines showed on the PC GPU run and headless. Found by colouring each face's rim differently in a debug build. Instead: Give a multi-piece model one shell when its pieces are not one size. Check the rim with a per-face colour debug capture before changing blend or alpha.

## Moved from PITFALLS.md (11 Dec 2026, audit phase 5a)

- **Headless captures need a virtual display.** Run
  `xvfb-run -a -s '-screen 0 1600x1000x24' env TERRANE_CAPTURE=preset:... TERRANE_CAPTURE_HOLD=2 target/release/terrane_app`
  and say the render is software (lavapipe), not the GPU.
- **A preset that exits non-zero is a bug, even when its shot is saved.** `Capture::current()` indexed past the last pose;
  #703 clamps it. Check the exit code and the file.
- **A preset cannot take its seed from its name.** `trail_s2026` drew seed 7 until the pose set one. Set `seed: Some(n)` on
  the pose (`capture.rs`, #697).
- **Headless shots cannot catch a short animation.** Every shot after a click on the 0.42 s door swing landed after it
  ended. Test the maths in a unit test and the end states headless; leave the mid-turn look to a GPU run.
- **Test the ground blend on a stepped edge too.** A path one block off gravel got no fringe on the PC: it is a side face,
  and the side rule had cut non-grass spill from above. Keep side faces spilling from non-grass blocks above or below.
- **Compute every per-source word from its own source.** A grass tint computed only when the U source was grass gave a
  grass V source tint 0, which drew black (#963). A zero tint is a bug.
- **Captures place the body without stepping it.** Player state such as `submerged` stays false in a capture, so the old
  underwater presets were never under water. Read state for the camera from the world at the eye (the water pass uses
  `Collision::water_top_at`), and check a new preset's picture, not its name.
- **Keep the level of detail out of bytes other data shares.** Water once packed the level with the block light: far
  water read lantern-lit and took the wrong crossfade level. Give each field its own bits and test the decode.

- **Creatures missing in a snap.sh view.** The PC check of the Garden paddock showed no animals: captures clear and freeze creatures unless the view name starts with `pens`. Instead: Name the view `pens_<x>`; check `creatures_frame` before reporting a creature as missing.
- **house_* capture presets miss the village.** On seed 7 the plaza is at (-95, 16), ground 57, but the presets assume the origin, so they frame empty land (21 Dec, seen in captures). Instead: Aim tools/snap.sh from village::plaza_centre.

- **Glyph font sits left of its cell in a browser.** The Codex glyph font gives every glyph a zero side bearing, so browsers push the ink to the left edge and icons look crooked. Instead: Write the real left bearing (xMin) and centre the ink, as icon_font in tools/site/build.py does.

- **CSS border on a cut corner.** A border on an element with clip-path is cut off at the corner, so the stroke breaks on the diagonal. Instead: Paint the stroke as the background and the fill as a layer 1 px smaller: --o and --f in site/css/controls.css.
- **Count vertices before designing a repeated model.** Solid 3D flower heads looked good but cost twice the old vertices and had to be redrawn (#1801). Instead: Set the old model's mean vertex count as a test first; for plants use crossed cards (flower_models.rs).

- **A flat card vanishes seen edge-on.** Side heads drawn on the two main crossed cards were single cards and thinned to a line (#1824). Instead: Give every bloom off the middle its own crossed card; look from eight yaws (spritesheet <dir> angles).

- **Never derive a grid lookup from an interpolated centre.** A swinging door read the shadow map at its cell's centre, a value that sits on a shadow-grid line and was passed per vertex; rounding differed per pixel, so it speckled and went dark against the standing door. Instead: Rebuild the point with floor() in the fragment shader and use the same offset as the standing shader (fine.wgsl centre, y + 0.2).

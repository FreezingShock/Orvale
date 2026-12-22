# Captures and screenshots

Read when you shoot a preset or `tools/snap.sh`, or judge a look from one. Rules for every change are in `CLAUDE.md`.

## How to work here

- A visual change adds or reuses a preset (`capture.rs`); look at the PNG yourself.
- Cloud shots are software Vulkan: say "seen on lavapipe". GPU-only bugs need the PC.
- While you work, `tools/check.sh` (about 3 min 40 s; `tools/check.sh ui` about 80 s): fails on any picture that moved.
  `WORLD CHANGED` means generation moved, so look at the world poses before `--accept world`.
- Quick views: `tools/snap.sh`; buildings: `tools/snap_site.sh <kind>`.

## Pitfalls

- **Headless captures need a virtual display.** Run
  `xvfb-run -a -s '-screen 0 1600x1000x24' env TERRANE_CAPTURE=preset:... TERRANE_CAPTURE_HOLD=2 target/release/terrane_app`
  and say the render is software (lavapipe), not the GPU.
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
- **Capture camera inside the scene it shoots.** The first log_natural pose sat inside a tree canopy, and the first log_axis pose stood in the next lab row, so the shot showed leaves or a neighbour row and not the block. Instead: Place capture poses by checking the scene around the target: at least one block of clearance from the lab rows, and aim at the centre of the target block (cell + 0.5).
- **Capture run exits 101 after its last shot.** capture.rs current() indexes past the last pose once the list is done, so every run saves its PNGs and then panics with exit 101 (seen 8 Dec, seed 7 run). Instead: Read the captures and treat a 101 after 'saved' as a capture-only exit, or fix the index guard in capture.rs.
- **A preset that exits non-zero is a bug, even when its shot is saved.** `Capture::current()` indexed past the last pose;
  #703 clamps it. Check the exit code and the file.
- **A preset cannot take its seed from its name.** `trail_s2026` drew seed 7 until the pose set one. Set `seed: Some(n)` on
  the pose (`capture.rs`, #697).
- **Headless shots cannot catch a short animation.** Every shot after a click on the 0.42 s door swing landed after it
  ended. Test the maths in a unit test and the end states headless; leave the mid-turn look to a GPU run.
- **Captures place the body without stepping it.** Player state such as `submerged` stays false in a capture, so the old
  underwater presets were never under water. Read state for the camera from the world at the eye (the water pass uses
  `Collision::water_top_at`), and check a new preset's picture, not its name.
- **Creatures missing in a snap.sh view.** The PC check of the Garden paddock showed no animals: captures clear and freeze creatures unless the view name starts with `pens`. Instead: Name the view `pens_<x>`; check `creatures_frame` before reporting a creature as missing.
- **house_* capture presets miss the village.** On seed 7 the plaza is at (-95, 16), ground 57, but the presets assume the origin, so they frame empty land (21 Dec, seen in captures). Instead: Aim tools/snap.sh from village::plaza_centre.
- **Pixel masks with a luminance threshold hide tint shifts.** A 25-level luminance threshold showed no change in a meadow patch whose red channel moved by about 35 at spots; the mean abs diff over the box was red +7. Judging by eye and by threshold gave different answers. Instead: For a colour change, report the mean absolute difference over a fixed box, per channel, and check the per-channel numbers before calling it clean or dull. Software renders only show the colour trend.
- **Pixel diff of two captures of one build.** Two captures of the same build differed over the whole panel (animation phase), so a before/after pixel diff could not show a small text change. Instead: Compare captures by eye, or freeze the animation clock before diffing. Say in the PR that the diff is inconclusive.
- **Headless frames are 500 to 900 ms, so a frame graph looks saturated.** The debug plate's graph and lows in lavapipe captures show only red hitch bars, so colours and scale cannot be judged. Instead: Look-check graph colours once with synthetic frame times in an uncommitted patch, say so, and leave the real judgment to the PC.
- **Captures never show streaming.** Capture presets set Pool::instant, so chunks appear at once and the ring bounds are final: every streaming fix since 7 Dec looked clean in captures while Nate still saw holes, stuck coarse LODs and drops in play (13 Dec). Instead: Judge streaming with the windowless stream check (TERRANE_STREAM_CHECK=all, real world thread and pool, counts holes, lag and drops over time), not with a capture. Use captures only for the settled picture.
- **Headless launcher capture.** The launcher panicked on 'libxkbcommon-x11.so could not be loaded' under Xvfb until the packages were installed, and the launcher has no capture preset. Instead: Run tools/setup_linux.sh first, then LIBGL_ALWAYS_SOFTWARE=1 xvfb-run, XDG_CONFIG_HOME pointing at a scratch folder (seeds history.tsv and notes.tsv), and xdotool mousemove then click to open a sheet, then import -window root. Seen on Linux software GL only, not on the PC.
- **Headless launcher clicks need xdotool.** Icon and sheet captures of the launcher could not be taken with import alone (no clicks). Instead: apt-get install xdotool under xvfb-run, then xdotool mousemove and click, then import -window root.
- **Aiming tools/snap.sh in the Garden blind.** Guessing eye heights for DIM=garden views put cameras inside cherry trees or foliage, and a small prop could not be judged. Instead: Print ground_top(x, z) for the target from a throwaway test first, stand 6 to 8 blocks off on open paving, and avoid the plaza planters (cherry crowns).
- **Repro needs the exact item.** A close-up capture of the sample drops had no plank in it, so it could not reproduce a streak on a dropped plank. Nate's object was not in the preset. Instead: Before debugging a visual report, check that the preset draws the exact item. Add it to the preset (hud_drops_plank does this). Headless shows the lines, but only a PC GPU check confirms the look.
- **Held tool facing needs a side-by-side.** The held hoe faced the wrong way, which was only seen in the first-person and third-person captures, not in the icons. Instead: Render the axe hold in the same run and compare the two side by side before merging. Use a software render only as a first check.

- **Creature presets on seed 7 stand inside a maple.** mob_* presets shot leaves only; the spawn grove grew over the pen Instead: use tools/snap.sh on open steppe, seed 7, 656 62.4 584 90 -7, until the presets move

- **Interface-only shots do not repeat.** TERRANE_CAPTURE_UI does not wait for the world, so the blur behind menus and the minimap differed between two runs of one binary. Instead: To compare pictures, use TERRANE_CAPTURE_VIEW=1 with TERRANE_CAPTURE_HOLD=4, not TERRANE_CAPTURE_UI.

- **Rebuild after you merge main.** A binary built before a fast-forward was used to record pictures, so the next build showed a new pause menu as a change. Instead: Build after the last merge of main, then record or compare.

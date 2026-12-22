# Captures and screenshots

Read when you shoot a preset or `tools/snap.sh`, or judge a look from one. Rules for every change are in `CLAUDE.md`.

## How to work here

- A visual change adds or reuses a preset (`capture.rs`); look at the PNG yourself.
- Cloud shots are software Vulkan: say "seen on lavapipe". GPU-only bugs need the PC.
- While you work, `tools/check.sh` (about 3 min 40 s; `tools/check.sh ui` about 80 s): fails on any picture that moved.
  `WORLD CHANGED` means generation moved, so look at the world poses before `--accept world`.
- Quick views: `tools/snap.sh`; buildings: `tools/snap_site.sh <kind>`.

## Pitfalls

- **Headless captures need a virtual display.** `xvfb-run -a -s '-screen 0 1600x1000x24' env TERRANE_CAPTURE=preset:... TERRANE_CAPTURE_HOLD=2 target/release/terrane_app`.
- **Lavapipe is not the GPU.** Brightness, transparency, timing and graph colours differ, and the LOD crossfade broke only on the PC (#142). Say "seen on lavapipe".
- **Captures never show streaming or motion.** Chunks load instantly, the body is not stepped (`submerged` stays false; read the world at the eye) and short animations are over. Use `TERRANE_STREAM_CHECK=all`, unit tests, or a GPU run.
- **Aim before you shoot.** Presets have framed canopies, lab rows, empty land (`house_*`, `mob_*` on seed 7) and guessed Garden heights. Leave a block of clearance, print `ground_top` first, and use `tools/snap.sh` (open steppe: seed 7, `656 62.4 584 90 -7`; village: from `village::plaza_centre`).
- **A snap view with no creatures.** Captures freeze and clear them unless the view name starts with `pens`.
- **The picture must contain the exact item.** Add the reported item to the preset first; compare a held tool side by side with the axe.
- **Poses carry settings.** Each starts in the default game mode. Set `seed: Some(n)` on the pose (a name does not). Frame logs need `TERRANE_FRAME_LOG_SETTLED=1` and `TERRANE_CAPTURE_HOLD`. Pin the title camera with `TERRANE_TITLE_YAW`, four yaws to see all sides.
- **A non-zero exit is a bug.** Even when the shot saved.
- **Compare like with like.** Baseline and change from the same commit, built after the last merge of main; a `+` on the build label means local edits.
- **Two shots of one build can differ.** Animation and unloaded backdrops move. Use `TERRANE_CAPTURE_VIEW=1` with `TERRANE_CAPTURE_HOLD=4`, not `TERRANE_CAPTURE_UI`. For colour, report per-channel mean difference over a fixed box; a luminance threshold hid a red +7.

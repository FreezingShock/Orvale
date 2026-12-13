# hud_full capture preset

## Made
- Preset `hud_full` (seed 7, the hud_xp spot): hud_xp setup, toast_stack, info sidebar demo, vitals pinned to a fresh hit,
  a hurt sheep and zombie staged 11-12 blocks ahead. Wired through the existing hooks (frame.rs, notify.rs, character.rs,
  info_side.rs, capture.rs); row added to docs/REFERENCE.md. Follows PR #1207 (chat fix, toast cap).

## Verified (and how)
- Headless lavapipe capture at 1470x956 on current main: /mnt/project-files/hud-declutter/hud_full_1470x956_main.png.

## Not verified
- Not seen on a real GPU. Nameplates sit under the toast stack in the 956 px shot (cap only applies under 800 px).

## Next
- Re-run at 1280x720 and 1920x1080 after any HUD layout change.

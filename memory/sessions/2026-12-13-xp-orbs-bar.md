# XP orbs, XP bar, level-up sound and toast

## Made
- `terrane_app/src/hud/xp.rs` (generic, no game names): orbs (fall, damped bounce, bob, drift in on a ramped
  steering curve, 0.6 s pickup delay, 6.5 block range), drawn as glowing voxel balls (core + 6 bumps + white heart,
  halo, short tail when drifting) whose colour drifts through mint/aqua/gold/rose/lilac. Upright XP bar right of the
  hotbar (Nate picked mockup C) with eased fill, run-to-top on level-up, level number pop; "LEVEL UP / Level N" toast.
- Drops: kills (sheep 2, zombie/skeleton 5), ores (`xp::ore_xp`), skill level-ups (11 XP lump). Sounds `XpOrb`,
  `XpLevelUp` (synth). Mint level-up motes and edge glow.
- Capture preset `hud_xp` (captures never pick up orbs).

## Verified (and how)
- `cargo test -p orvale_core`, boundaries test, `cargo check -p orvale_game`; headless capture `hud_xp` (lavapipe)
  shows orbs, bar and toast: /mnt/project-files/xp-system/hud_xp_orbs_bar_toast.png.

## Not verified
- Not seen on a real GPU or in motion; drift feel and sounds unheard. Bar sits close to the N/M/E/Esc buttons.

## Next
- XP bottle item; XP from smelting, breeding, fishing; a TERRANE_INPUT script that kills/mines and checks the level.

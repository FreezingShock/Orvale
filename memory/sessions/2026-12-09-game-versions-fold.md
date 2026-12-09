---
name: game-versions-fold
description: Session 9 Dec 2026: the in-game Updates page folds milestones like the launcher's Update log (part 2 of the launcher panel work).
---
# Session: in-game versions page (9 Dec 2026)

## Made
- `crates/orvale_game/src/menu/versions.rs`: each milestone is a collapsing header; the newest opens, the rest start folded.
  Same rule as the launcher's Update log (launcher-modals session, PR #776).

## Verified
- `cargo build -p orvale_game` passes (Linux).
- Headless `preset:versions` capture before and after: `/mnt/project-files/launcher-panels/game_versions_before.png`
  (all groups expanded) and `game_versions_after.png` (groups folded).

## Not verified
- Windows and Mac builds: CI only. Not seen on the PC GPU.
- Back button and scroll behaviour with folded groups: not tested by hand.

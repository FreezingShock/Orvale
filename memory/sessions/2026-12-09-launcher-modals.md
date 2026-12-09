---
name: launcher-modals
description: Session 9 Dec 2026: launcher Update log, How to play and Settings as centred modals; update log merged with latest, milestones collapsible.
---
# Session: launcher modals and the update log (9 Dec 2026)

## Made
- Settings, How to play and the Update log are centred modals (`modal_panel`, 680 px, Escape and backdrop close). The
  side sheet (`sheet_panel`) and its Latest sheet are gone.
- The "Latest update" card opens the Update log. The log opens with one LATEST card (`latest_hero`).
- Each milestone is a collapsing header (`milestone_block`). The first group opens; the rest start folded.

## Verified
- `cargo build -p orvale_launcher` and `cargo test -p orvale_launcher` pass (Linux).
- Headless capture with xdotool clicks: `/mnt/project-files/launcher-panels/after_updates.png`, `after_settings.png`.

## Not verified
- Windows and Mac: CI only. Not seen on the PC GPU yet.
- Help screen after capture not reviewed by eye.

## Next
- In-game versions panel to mirror this style (PR 2).
- Faster, clearer auto-update, benched (PR 3).

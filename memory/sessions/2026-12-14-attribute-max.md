# Attribute max in the stat tooltip (14 Dec 2026)

## Made
- Nate picked option A: the cap is a "Maximum" row under the description in the stat hover card (`stat_tip`), only for capped stats. No "/ max" next to any number (header total and the group-card rows are plain now).
- `stats::total_text` no longer adds the cap. Magic Find cap removed (uncapped since #1386). Capped: Speed 400, Attack Speed 100, Crit Chance 100%, Fishing Speed 300, Reach 15, Ward 60%, Fall Guard 80%.

## Verified (and how)
- `cargo test -p orvale_core the_total_has` passes; release build of orvale_game compiles.
- Mockup captures (lavapipe, Attack Speed) in /mnt/project-files/attribute-max/. Final code not re-captured.

## Not verified
- Real-GPU look. Final build not seen running.

## Next
- Nothing required.

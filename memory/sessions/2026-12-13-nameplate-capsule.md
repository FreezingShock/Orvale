# 2026-12-13: creature nameplates, Capsule style

## Made
- Nathan picked option B (Capsule) from the mockup sheet (`/mnt/project-files/nameplates/nameplate_options.png`).
- `crowd.rs` `overlay_ui`: heart tab plus glass bar with the count printed on it, name floating above, a tick every
  10 HP, cream trail of lost health (holds 0.35 s, drains), fill pulses under 25%, red for hostiles, green for passive.
- `Bar` gained `id`, `max`, `hostile`, `icon`; `frame.rs` `creature_overlay` fills them (Zombie and Skeleton hostile).

## Verified (and how)
- `cargo build --release -p orvale_game`; `cargo test -p terrane_app crowd`; headless captures `mob_fight`, `mob_hostiles`.
## Not verified
- Real GPU look; low-health pulse and ghost trail (static captures only); passive green bar on a hit sheep.
- Not built from the mockup: aim-expand plate, burning flame icon (needs aim ray and a burning flag in `Shown`).
## Next
- Aim-expand plate with tag line; burning icon; check distance scaling in a crowd on the PC.

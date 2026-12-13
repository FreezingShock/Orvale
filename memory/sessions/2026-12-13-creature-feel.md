# 2026-12-13 Creature animation and feel

## Made
- Three new joints in `terrane_core::anim` (TAIL from the hips, EAR_L and EAR_R from the head; JOINTS 12 -> 15, `actor.wgsl` array 15, side signs in `actor.rs`).
- Sheep, hare, deer and fox rigs carry the tail and both ears as their own parts (`look.rs`, helper `extras`).
- `look::pose`: ear flicks on each ear's own beat, ears pinned back when fleeing, perked when looking up, wiggling while chewing; tail swish, walking sway, grazing wag (sheep), flag when fleeing (deer lifts its white tail). Deer, hare and fox stop and scan head-up; a deer lifts out of the grass between bites. New `Gait.seed` and `Gait.level`.
- Herds: wander target drifts 30% toward the herd middle, pull radius 6 -> 4.5; a member that bolts startles herd-mates within 9 blocks (`ALARM_RANGE`), who run a shorter spell (cannot chain).
- Hostiles stand up to 6% bigger at Lv 100 (visual only, hitbox unchanged).
- Tests: rig has ears and tail, they move, fleeing deer flags tail, level size.

## Verified
- `cargo test -p orvale_core --lib creatures` (75 pass), `cargo test -p terrane_core` pass, release build of orvale_game.
- Headless lavapipe captures mob_wild, mob_fox, mob_poses: all four species draw with ears and tail intact (/mnt/project-files/creature-feel/). crowd_bench: upload 54.8 KB/frame at 48 figures (about +7 KB from the extra matrices), CPU 0.02 ms.

## Not verified
- Motion on a real GPU or live (captures are still frames): flick rate, scan timing, tail flag read, ear sign (back vs forward) when moving. Herd alarm only covered by reasoning, no live run. No before/after frame-time on the PC. Mac not run.

## Next
- PC run of mob_wild/mob_fox plus a live look; tune `pulse` rates and `ALARM_RANGE`. Hostile level feel beyond size (stance, colour) is open.

# Combat numbers (13 Dec 2026)

Measured from the tables with `cargo test -p orvale_core --lib ttk_table -- --nocapture` (`combat_feel.rs`). Strength 0, no
crit, one blow about every 0.3 s (the 0.25 s input cap plus wind-up; the 0.2 s per-creature cooldown no longer drops
combo hit 2). Bow shots are one per draw plus 0.18 s recovery. **Not played live**: these are table numbers.

## Sword time to kill (hits, seconds to the killing blow)
| Weapon (hit) | Sheep 20 | Zombie 60 | Skeleton 45 | Hare 8 | Deer 40 |
|---|---|---|---|---|---|
| Hand (5) | 4h 0.9s | 12h 3.3s | 9h 2.4s | 2h 0.3s | 8h 2.1s |
| T1 (9) | 3h 0.6s | 7h 1.8s | 5h 1.2s | 1h 0 | 5h 1.2s |
| T2 (12) | 2h 0.3s | 5h 1.2s | 4h 0.9s | 1h | 4h 0.9s |
| T3 (15) | 2h 0.3s | 4h 0.9s | 3h 0.6s | 1h | 3h 0.6s |
| T4 (18) | 2h 0.3s | 4h 0.9s | 3h 0.6s | 1h | 3h 0.6s |
| T5 (21) | 1h | 3h 0.6s | 3h 0.6s | 1h | 2h 0.3s |
| T6 (24) | 1h | 3h 0.6s | 2h 0.3s | 1h | 2h 0.3s |
| T7 (27) | 1h | 3h 0.6s | 2h 0.3s | 1h | 2h 0.3s |
| T8 (30) | 1h | 2h 0.3s | 2h 0.3s | 1h | 2h 0.3s |

## Oak Bow (no Strength)
Damage 6 / 10 / 14 (x1.5 crit on a full draw = 21) at 0.35 / 0.75 / 1.2 s draw. Blows to kill at 6 / 10 / 21:
sheep 4 / 2 / 1, zombie 10 / 6 / 3, skeleton 8 / 5 / 3, hare 2 / 1 / 1, deer 7 / 4 / 2. Damage per second of spam: stage 1
11, stage 2 11, full 15. A T1 sword does about 30, so the bow trades damage for range and is not the better melee.

## What looks weak (for Nate)
- The tier curve is linear (+3 per tier) over a flat creature health, so a T8 sword makes a zombie a two-hit mob
  (0.3 s) while T1 takes seven. Hostiles go trivial well before the top tier. Cheapest fix is health that scales with
  distance from spawn, or a Defense stat on hostiles; both are Nate's picks, so nothing changed.
- Stage 1 and stage 2 of the bow give the same damage per second, so the half draw has no reason to exist.
  The bow thread owns that table; not touched.

## What changed (setting `combat_feel`, Options > Controls "Weighty hits", on by default)
- Melee hit-stop: 0.03 s plain, +0.03 crit, +0.04 kill, capped 0.09 s (was a flat 0.025 s).
- Slam: 0.03 s on bare ground, 0.08 s when it hurt something (was 0.05 s on anything).
- Knockback: flat push x kind weight (hare 1.25, sheep 1.0, skeleton 0.9, deer 0.85, zombie 0.75) x (0.85 to 1.35 by the
  blow's share of the target's health). Applies to melee and slam. Arrows and abilities keep their own push.
Off restores the old numbers exactly.

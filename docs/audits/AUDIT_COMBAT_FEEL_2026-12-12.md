# Combat feel audit (12 Dec 2026)

Method: read the code and tables against Nate's 11 Dec picks (`memory/decisions/2026-12-11-combat-moves.md`).
**Not run:** no build, no TERRANE_INPUT script, no filmstrip. Everything below is derived from the source and is
unverified in play. The PC run in "Next" is what turns these into facts. Bow code is left to the bow thread.

## Matches the picks
- Sword combo of three, link 0.45 s, input cap 0.25 s, slam (2+ blocks, 26 b/s), slide sweep, crouch stab, tool strokes: all as decided (`combat_moves.rs`).
- Damage formula, crit roll, crit glow (`on_struck`), knockback (5, +2 on crit, 8 for abilities) are wired and consistent between melee, arrows and abilities.

## Findings, ranked
1. **Fast clicking drops combo hit 2 (likely).** `HIT_COOLDOWN` is 0.3 s per creature (`creatures/mod.rs:57`).
   Hit 1 opens at 0.108 s, the earliest legal press (0.25 s cap) opens hit 2 at about 0.344 s, a gap of 0.236 s. The
   backhand swings through the creature and does nothing: no number, flash or sound. Hit 3 is fine (gap about 0.34 s).
   Fix: cooldown 0.2 s. This also lets an ability land right after a melee hit (today it is silently refused inside 0.3 s). Raises
   top melee damage rate and arrow stacking, so it is a taste call.
2. **Guard does nothing.** Right-click raises the arm, but `hostile_hit` (`frame.rs:2706`) never reads it: no damage cut, no knockback cut, no sound. It reads as a bug to a player. Needs Nate's rule.
3. **Slam lands no damage.** The hit window opens at the dive start (0.42 share), in the air, so `creature_strike` hits only what is under the crosshair then. The landing has dust, a camera kick and hit-stop but hurts nothing, even a zombie it lands on.
4. **Sheep have no stagger** (`STAGGER` 0), so a sheep takes a hit with only flash and knockback. Fine for sheep, noted.
5. **Hit-stop 0.025 s on melee hits, 0.05 s on the slam landing** (even on empty ground). Sound judgement needs real play.
6. **Player taking a hit:** knockback 5 b/s with lift 4.0 and no camera kick or flash was found in `hostile_hit`. Unverified in play.

## Taste choices for Nate
- A. Combo hit cooldown: 0.2 s (recommended) / keep 0.3 s.
- B. Guard: cuts melee and arrow damage by half and soaks the push (recommended) / only blocks the push / stays visual.
- C. Slam landing: hits every creature within about 2.5 blocks of the landing, with ability knockback (recommended) / stays visual.

## Next
PC run (one job): `combat_*` and `hand_hold_*` presets plus a script that summons a zombie, three-clicks at the fastest rate, slams onto it, guards a zombie swing. Then act on A to C.

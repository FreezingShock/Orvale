# 2026-12-14 Sweep: real values, per-chop roll, talisman rebalance

## Made
- Removed the "old sources count a tenth" scaling: every row now sums exactly to the Sweep total, the /attribute cheat counts 1:1.
- Converted old Chop Power sources: talismans (acorn 0.5, elder seed 1.5, seedling 0.5, pine cone 0.5, sugar cone 1, elder cone 1.5, foraging crests 0.5/1/2), companion fox 0.1 to 1 and Old Grove perk 1, Timbercut 0.05 per level, reforges /10 (Wildwood 0.2..1.5 and so on). Collections: only the Oak Log last milestone gives Sweep +1 (the other chop_power rewards were removed).
- Fraction roll is a fresh random roll per chop (clock nanos mixed with the cell), not fixed by cell. Stat text explains it.

## Verified
- orvale_core tests, boundary guard pass.

## Not verified
- terrane_app not built here (CI). Not played.

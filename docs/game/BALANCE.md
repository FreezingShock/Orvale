# Balance table (8 Dec 2026)

Answers the five open balance questions. Nate adjusts the numbers here; the code takes them from the constants named below.
Reference pacing is SkyBlock-like: early levels come fast, the cap is 50, and base Health and Speed are 100.

Time estimates assume a skill earns about 1 XP per second of focused play. That rate is an assumption, not a measured number. Use it only to compare curves against each other.

## 1. XP curve (wired)

Total XP to reach level L is `20 L + 4 L²`, capped at level 50. The code is `gameplay/stat.rs`.

| Level | Total XP | Step into the level | Time at 1 XP/s |
| --- | --- | --- | --- |
| 1 | 24 | 24 | 0.4 min |
| 5 | 200 | 48 | 3 min |
| 10 | 600 | 96 | 10 min |
| 20 | 2,000 | 176 | 33 min |
| 30 | 4,200 | 256 | 70 min |
| 40 | 7,200 | 336 | 2 h |
| 50 (cap) | 11,000 | 416 | 3 h |

For comparison, the old curve (`40 L²`, cap 99) needed 4,000 XP for level 10 and 100,000 for level 50. The new curve reaches level 10 about 6.7 times faster and the cap about 9 times faster. Early levels feel quick, and the last levels still take a real session.

Heirloom seeds (`hub/mod.rs`, one per 10 levels above 20) still work. With the cap at 50, the top earns 3 per skill, not 7.

## 2. Armour Health and Defense (already in code; correction)

Health and Defense on armour are already wired, not missing. Each piece gives them in `stats.rs` (`gear_lines`), and each armour set's two- and four-piece bonuses are rows in `stats.rs` (`set_rows`). Current per-piece values:

| Tier | Health per piece (5 + 5 × tier) | Defense per piece (2 + 2 × tier) |
| --- | --- | --- |
| 1 | 10 | 4 |
| 4 | 25 | 10 |
| 8 | 45 | 18 |

Base Health is 100 (`stats.rs`). The earlier table in this doc proposed 5 × tier and 2 × tier per piece, with a flat +4 Health and +8 Defense per tier for the 2- and 4-piece bonuses. Those would replace the current numbers, and the per-set rows already differ by set. Nate decides whether to keep the current numbers or to adopt that table. Nothing has been changed yet.

## 3. Sword power per tier (kept)

Power is `1 + 3 × tier`, so tier 1 is 4 and tier 8 is 25. This is already how `gameplay/data.rs` runs it, so no change is needed. The jump from tier 1 to tier 2 is 75 percent (4 to 7). From tier 2 to tier 3 it is 43 percent (7 to 10). Later tiers are steadier.

## 4. Skill button gates (kept)

Buttons open at skill levels 0, 3, 8 and 14. With the new curve those gates come at about 0, 2, 7 and 18 minutes of play (total XP 0, 96, 416 and 1,064). The first three land in the first seven minutes, which suits the start. The 14 gate is special-cased in `buttons/tracks.rs`, so moving it needs a code change too. Later gates (for example 25 and 40 under the 50 cap) can be added when the mid-game tracks exist.

## 5. Collection tiers (wired)

Tiers are now 10, 40, 150, 400 and 1,000 items (were 10, 50, 200, 500 and 1,500). The first tier is unchanged. The top tier is reachable in a play session of mining, not only over many sessions. Tier counts are in `gameplay/collection.rs`.

## What changed in code

- `gameplay/stat.rs`: the XP curve and the level cap of 50.
- `gameplay/collection.rs`: the collection tier counts.
- Tests updated where they pinned the old numbers: the untrained level now starts at 24 XP, Knot at the cap is 25 percent (was 49.5 percent at level 99), and one saved collection tier is 5.

## Not wired, and the decision it needs

- **Knot:** it adds 0.5 percent a level, and the cap is now 50 instead of 99. Its maximum fell from 49.5 percent to 25 percent. Either accept that, or double Knot's per-level amount to 1 percent. That is a design call for Nate.
- **Armour Health and Defense:** already in the code. Nate decides whether to keep the current numbers or adopt the table in section 2.
- **Existing saves:** XP is stored as a total, so every save's levels now follow the new curve. Any skill with more than 11,000 XP is capped at level 50 at once, and anyone below that gets a level from the new table. Heirloom seeds from older high levels shrink to the cap. Nate should decide whether to accept this or to convert old saves.

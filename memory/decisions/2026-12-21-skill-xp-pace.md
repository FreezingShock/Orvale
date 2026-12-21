# Skill pace: level 10 in about an hour

Status: accepted (Nathan, 21 Dec 2026, "about 10x faster"). Rates below are first picks, not play-tested.

The level table is Nathan's and did not move (Lv 10 = 9,925 XP). Only XP per action changed. The rates assume:

| Skill | XP per action | Assumed pace of normal play | Actions to Lv 10 | About |
| --- | --- | --- | --- | --- |
| Farming | ripe 8, then 6, 4, 2 (his 4:3:2:1) | 20 ripe crops a minute in the Garden | 1,241 | 60 min |
| Fishing | 30, uncommon 50, pearl 90 (was 3, 5, 9) | a catch every 12 s | about 300 | 60 min |
| Combat | zombie 48, skeleton 60 (x6) | 3 hostiles a minute, at night or underground | about 185 | 60 min |
| Enchanting | every enchant's base XP x10 | limited by Lapis, not time | 15 to 70 writes | unknown |
| Mining | 5 a block (was 2) | 2,000 blocks an hour | 1,985 | 60 min |
| Foraging | 12 a log (was 2) | 830 logs an hour | 828 | 60 min |

Also: holding the button on a plant the Garden replants now breaks it once per press (`mining.rs`, `swept`), because a
held button broke a stage-0 crop again and again.

A crop or cherry bush at stage 0 (just sown or replanted) pays no Farming XP, so re-clicking it earns nothing. Stages
that have grown keep Nathan's ladder. This replaces the 18 Dec "1 otherwise" for stage 0 (Nathan confirmed zero, 21 Dec).

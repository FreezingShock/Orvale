# Faster skill levels

## Made
XP per action raised for Farming, Fishing, Combat, Enchanting, Mining and Foraging (on top of #1800) (`memory/decisions/2026-12-21-skill-xp-pace.md`).
A held button no longer re-breaks a replanted plant. A Mining block or log the player put down trains nothing
when broken (`orvale_core::placed`, saved as `placed.dat` in the world folder). Player XP and the level table are unchanged.

## Verified
`cargo test --release -p orvale_core`, fmt. New test `holding_on_a_replanted_plant_breaks_it_once`.

## Not verified
Nothing was played. The paces in the decision file are assumptions.

## Next
Time real play per skill and retune. Still open: click-spamming a stage-0 crop, sweeping young fields, and bonus drops
fixed per cell; blocks placed before this change are not marked (Lapis from one gravel cell feeds Enchanting). Faster levels also mean more Hearth XP and Player XP
from level-ups.

# Stat chain boost on the button line

Status: Accepted (Nate, 6 Dec 2026, decision card: "Additive per point").

Each stat point boosts the gain of the button below it in the chain. The percent rises by 25 per step:

| Stat owned | Boosts gain of | Percent per point |
| --- | --- | --- |
| Grain | Sapphire (General) | 100% |
| Knot | Grain (Farming) | 125% |
| Hardness | Knot (Foraging) | 150% |
| Ruby | Hardness (Mining) | 175% |
| Pearl | Ruby (Combat) | 200% |

Fishing (Pearl) has nothing above it, so its own gain is never boosted.

Rules:
- Gain = base gain * (100 + percent * points) / 100, rounded down. With no points it is the base gain.
- Additive per point, uncapped. Ten Grain makes a General press give 11 Sapphire.
- Costs never change. The boost reads the stat counts before the press, and the press spends only its feeder.
- Tier multipliers still apply to the base gain.

Code: `buttons::Skill::booster`, `boost_per_point`, `Ledger::gain_now`, `sidebar::BoostLine`. Tooltip row "Boost".

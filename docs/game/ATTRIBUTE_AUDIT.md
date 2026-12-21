# Attribute wiring audit (18 Dec 2026)

Gameplay read = what changes the game. Sources feed `stats::totals` (base, worn gear and held spear or hoe, talismans,
companion, Hearth Level and Mark, Bestiary Health, race, food, enchants, reforges, set bonuses, collections, cheats,
and since this audit skill levels for Combat, Foraging and Fishing).

| Attribute | Gameplay read | Status |
|---|---|---|
| Health, Defense, Ward, Fall Guard, Regeneration, Intelligence, Mana Regen | health.rs, frame.rs, hud | live |
| Strength, Crit Chance, Crit Damage | creatures/damage.rs | live |
| Attack Speed | swing scale (frame.rs, character.rs) | live |
| Reach | frame.rs | live |
| Speed | ground speed (frame.rs, since #1669) | live |
| Jump Height | frame.rs | live |
| Pickup Range | hud pick_up, XP orbs | live |
| Mining / Foraging / Farming Fortune | block drops (frame.rs) | live |
| Reap | ripe crops joined to a broken ripe crop (worker.rs, `orvale_core::reaping`) | live |
| Mining Speed, Breaking Power | mining.rs | live: skill and collections via `mining_mods`; gear, talismans, enchants and food added in this audit |
| Chop Power (Sweep) | breaking.rs | live |
| Fishing Speed, Treasure Chance | character.rs | live |
| Magic Find | Bestiary drops | live |
| XP Gain | `stats::xp_with_wisdom` (this audit) | live |
| Wisdom (Combat, Mining, Foraging, Farming, Fishing) | `xp_with_wisdom` | live |
| Wisdom Enchanting | station.rs | live |
| Wisdom Carpentry | none: no Carpentry skill in `Skill` | no effect |
| Perfect Chance, Perfect Yield | only the old press minigame (`gameplay/profile.rs`), not reachable in the app | no effect |
| Respiration | no drowning yet | no effect |

Fixed here: Combat, Foraging and Fishing level lines were shown on the skill page but never reached the totals;
gear Mining Speed and Breaking Power never reached mining; XP Gain never changed XP. Mining and Farming skill-level
lines stay in their pipelines (adding them to totals would count them twice; a test guards it).

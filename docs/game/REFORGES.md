# Reforges

Status: live on main from the reforge overhaul (12 Dec 2026). Code: `orvale_core::gameplay::reforge` (rules) and
`gameplay::data::PREFIXES` (data). The anvil (`gameplay::station::reforge`) calls `reforge::total_weight` and
`reforge::pick_prefix`; both keep their signatures, so the anvil UI did not change.

## Rules

- A piece holds one prefix. A reforge pays the piece's `reforge_cost` and rolls a new prefix from the wheel of
  prefixes that fit the piece. How reforges are obtained will change (anvil thread); the data stays.
- **Grade** (Common, Uncommon, Rare, Epic, Legendary) is how rare a prefix is on the wheel. Weight per prefix:
  12 / 9 / 6 / 3 / 1. Rarer grades carry more stats or a sharper niche.
- **Item rarity** still sets the size: each bonus has a value per rarity, Uncommon to Divine (index 1 to 6).
  New prefixes use the ramp 1, 2, 3, 4.5, 6, 8 times their Uncommon value, rounded. The 22 older prefixes keep
  their #663 numbers.
- **Trade-offs**: a bonus may be negative. Only Uncommon and higher grades have a catch; Common prefixes are pure.
  The minus grows with item rarity, like the plus.
- **Families**: categories are the four broad ones (Weapon, Tool, Armour, Accessory) plus five tool families:
  Mining (pickaxe + Mine press tool), Digging (shovel), Chopping (axe + Chop press tool), Farming (hoe + Forage
  press tool), Fishing (rod). Older tool prefixes were moved to their family: Cragged no longer rolls on a rod.
- Every prefix has a one-line use case (`blurb`), shown on the tooltip as `Name reforge (Grade): use`.
- Tests: every family has at least 8 prefixes and a Common to Epic spread; no two prefixes in the same categories
  give the same stat set; weight equals grade weight; Common has no minus.

## Design calls

1. Grade is a property of the prefix, not a gate on the item, so `pick_prefix(layer, roll)` stays the anvil API.
2. Enchant-only stats stay out of reforges: Ward, Fall Guard and the Wisdom stats.
3. Names avoid Hypixel SkyBlock reforge names and the catalogue and enchant keys (a test checks keys; Bulwark was
   an enchant, so the armour wall is Rampart). Keen and Mossy are kept from #663 for save keys but share a word
   with SkyBlock; rename candidates if Nate wants.
4. Each Legendary is "the top roll" of its family and the only grade with a no-catch multi-stat line,
   except Kingsfall and Oldgrowth, which keep a small catch.
5. Numbers are first-pass balance, unplayed.

## Table

Values: Uncommon / Divine for the bonus.

| Prefix | Grade | Fits | Bonus | Use |
|---|---|---|---|---|
| Swift | Common | press tools | press speed +15-30% by tier | Faster presses for the tool's own action. |
| Keen | Common | press tools | Perfect chance +4-8% by tier | A Good press is more often Perfect. |
| Cinder | Common | Weapon | Strength +3 / 24 | Plain hitting power. |
| Ardent | Common | Weapon | CritDamage +2 / 10 | Bigger crits for builds that already land them. |
| Flintedge | Common | Weapon | CritChance +1 / 6 | More crits, for builds short on Crit Chance. |
| Quick | Common | Weapon, Tool | AttackSpeed +3 / 16 | Faster swings with any held tool. |
| Vesper | Uncommon | Weapon | Strength +2 / 16, CritChance +1 / 8 | An even spread: the safe pick while gear is still mixed. |
| Lancing | Uncommon | Weapon | Reach +0.2 / 1.6, AttackSpeed -2 / -16 | Hit from further off at the cost of a slower swing. |
| Brutish | Rare | Weapon | Strength +6 / 48, AttackSpeed -4 / -32 | Heavy, slow blows: best on slam and charged attacks. |
| Needlepoint | Rare | Weapon | CritChance +3 / 24, Strength -2 / -16 | Fishes for crits, gives up base damage. |
| Parrying | Rare | Weapon | Defense +3 / 24, Strength +2 / 16 | A guard-minded blade that also hardens you. |
| Runed | Epic | Weapon | Intelligence +8 / 64, Strength +2 / 16 | More mana for sword abilities. |
| Stormcall | Epic | Weapon | AttackSpeed +5 / 40, CritChance +2 / 16 | Fast crit flurries for combo chains. |
| Bloodmoon | Epic | Weapon | CritDamage +6 / 48, Health -5 / -40 | A glass cannon: huge crits, thinner life. |
| Kingsfall | Legendary | Weapon | Strength +6 / 48, CritDamage +5 / 40, CritChance +2 / 16, Defense -3 / -24 | The top damage roll, paid for in armour. |
| Tireless | Uncommon | Tool | AttackSpeed +2 / 16, Speed +2 / 16 | Move and work a little faster on long trips. |
| Seeking | Rare | Tool | MagicFind +1 / 8 | Rare drops come up more often, whatever you gather. |
| Masterwork | Epic | Tool | PerfectChance +2 / 16, PerfectYield +2 / 16 | For press play: more Perfects, and each one pays more. |
| Cragged | Common | Mining | MiningSpeed +3 / 18 | Breaks stone faster. |
| Verge | Common | Mining, Digging | BreakingPower +1 / 5 | Reaches harder blocks a step sooner. |
| Deepcut | Uncommon | Mining | MiningSpeed +4 / 32, BreakingPower +1 / 8 | Speed and reach together for the early climb. |
| Delver | Rare | Mining | PressureResist +4 / 32, MiningSpeed +3 / 24 | Built for Deepdelve: shrugs off depth pressure. |
| Veinseeker | Rare | Mining | MiningFortune +6 / 48, MiningSpeed -4 / -32 | Slower, but every ore gives more. |
| Quarryborn | Epic | Mining | MiningSpeed +10 / 80, MiningFortune -3 / -24 | Clears stone fast for tunnels, not for ore. |
| Motherlode | Legendary | Mining | MiningFortune +10 / 80, MiningSpeed +6 / 48, MagicFind +1 / 8 | The best pickaxe roll with no catch. |
| Trenching | Uncommon | Digging | MiningSpeed +4 / 32, Speed +1 / 8 | Fast earthworks and quick footing. |
| Sifting | Rare | Digging | MagicFind +1 / 8, MiningFortune +3 / 24 | Finds more in sand and gravel. |
| Earthmover | Epic | Digging | MiningSpeed +10 / 80, AttackSpeed -3 / -24 | Moves hills; clumsy for anything else. |
| Wildwood | Common | Chopping | ChopPower +2 / 15 | Fells trees faster. |
| Greenway | Common | Chopping | ForagingFortune +1 / 6 | More logs from each tree. |
| Timberline | Uncommon | Chopping | ChopPower +3 / 24, ForagingFortune +2 / 16 | An all-round woodcutter's edge. |
| Splitgrain | Rare | Chopping | ChopPower +8 / 64, AttackSpeed -3 / -24 | Big chops, slow swing. |
| Elderbough | Epic | Chopping | ForagingFortune +8 / 64, MagicFind +1 / 8 | Logs, and now and then a rare find in the canopy. |
| Oldgrowth | Legendary | Chopping | ChopPower +10 / 80, ForagingFortune +8 / 64, Speed -3 / -24 | The top axe roll; you walk a touch slower. |
| Furrowed | Common | Farming | FarmingFortune +2 / 10 | More crops per harvest. |
| Harvestide | Uncommon | Farming | FarmingFortune +3 / 24, PerfectYield +1 / 8 | Crops and Perfect pay both rise. |
| Rainfed | Rare | Farming | FarmingFortune +6 / 48, Speed -3 / -24 | Patient farming: big harvests, slow feet. |
| Sowsong | Epic | Farming | PerfectYield +3 / 24, PerfectChance +1 / 8 | For players who land Perfect presses in the field. |
| Cornucopian | Legendary | Farming | FarmingFortune +10 / 80, PerfectYield +4 / 32, Health +5 / 40 | The top farming roll, with a farmhand's toughness. |
| Tidewise | Common | Fishing | FishingSpeed +2 / 12 | Bites come sooner. |
| Driftline | Uncommon | Fishing | FishingSpeed +3 / 24, MagicFind +1 / 8 | Quicker bites, now and then a rare one. |
| Stillwater | Rare | Fishing | MagicFind +2 / 16, FishingSpeed -4 / -32 | Waits longer for better catches. |
| Brineborn | Epic | Fishing | FishingSpeed +8 / 64, Respiration +5 / 40 | For fishing from under the surface. |
| Leviathan | Legendary | Fishing | FishingSpeed +10 / 80, MagicFind +3 / 24, Strength +3 / 24 | The top rod roll; hits back at what it hooks. |
| Hearty | Common | Armour | Health +5 / 30 | More life. |
| Stoneheart | Common | Armour | Defense +2 / 11 | Takes less from each hit. |
| Ironbark | Common | Armour | Health +3 / 15, Defense +1 / 6 | A little life and a little armour. |
| Mossy | Common | Armour, Accessory | Regeneration +1 / 6 | Heals faster between fights. |
| Sunlit | Common | Armour, Accessory | Speed +2 / 11 | Walks faster. |
| Wayfarer | Uncommon | Armour | Speed +3 / 24, Health +3 / 24 | For explorers: pace and a cushion. |
| Tidebound | Uncommon | Armour | Respiration +6 / 48, PressureResist +2 / 16 | Longer under water and deeper down. |
| Rampart | Rare | Armour | Defense +6 / 48, Speed -3 / -24 | A wall: much harder to hurt, slower to move. |
| Featherstep | Rare | Armour | Speed +6 / 48, Defense -2 / -16 | Light kit for runners. |
| Cragmantle | Rare | Armour | MiningSpeed +3 / 24, Defense +2 / 16 | Mining gear that still blocks. |
| Fieldworn | Rare | Armour | FarmingFortune +3 / 24, Health +3 / 24 | Farm clothes with some padding. |
| Warcrest | Epic | Armour | Strength +4 / 32, CritDamage +3 / 24 | Armour that hits: for fighters who trust their dodge. |
| Sagewoven | Epic | Armour | Intelligence +8 / 64, Defense -2 / -16 | Mana over armour, for ability users. |
| Dawnward | Legendary | Armour | Health +10 / 80, Defense +6 / 48, Regeneration +2 / 16 | The top armour roll. |
| Thrifty | Common | Accessory | XpGain +1 / 6 | More skill XP. |
| Brassleaf | Common | Accessory | PerfectYield +1 / 6 | Perfect presses pay more. |
| Trefoil | Common | Accessory | ForagingFortune +3 / 15 | More from foraging. |
| Dusk | Common | Accessory | Intelligence +10 / 60 | More mana. |
| Glimmer | Common | Mining, Accessory | MiningFortune +1 / 6 | More ore. |
| Starlit | Uncommon | Accessory | MagicFind +1 / 8 | A small nudge to rare drops. |
| Wandering | Rare | Accessory | Speed +4 / 32, XpGain +1 / 8 | Travel fast and learn on the way. |
| Whetted | Rare | Accessory | CritChance +1 / 8, Strength +2 / 16 | A fighter's charm. |
| Lodestone | Epic | Accessory | MiningFortune +3 / 24, MiningSpeed +3 / 24 | A miner's charm. |
| Twinfate | Epic | Accessory | MagicFind +3 / 24, Health -5 / -40 | Luck at a price. |
| Hearthbound | Legendary | Accessory | XpGain +3 / 24, Intelligence +5 / 40, Health +5 / 40 | The top charm roll: learn faster, and a bit of everything. |

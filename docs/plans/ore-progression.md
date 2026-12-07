# Ore and gear progression chain (draft for Nate)

Status: **proposal, revised 7 Dec after Nate's feedback (tiers 1 to 4 reworked so each metal leads into the next). Not approved.** Nothing in code changes until Nate picks the open choices in section 5.
Owner thread: "Design the ore and gear progression chain" (7 Dec 2026).

## 1. What exists today (verified in code, 7 Dec)

- Pick tiers: wood, stone, iron. Break speed is `SPEED_PER_TIER` (2.0) times the tier number: 2x, 4x, 6x (`crates/orvale_core/src/breaking.rs`).
- Ore gates use pick tier only: coal needs a wood pick, iron ore a stone pick, gold ore an iron pick (`breaking.rs`, `blocks.rs`).
- Armour: four slots (helmet, chestplate, leggings, boots) with no material tiers and no set bonus (`gameplay/item.rs`, the `Armour` enum).
- Mining perk: +4% Double Ore Chance (`buttons/perks.rs`, #325). Button levels run to 50 (`docs/plans/skill-stats.md`).
- Mining thread registers coal, cobblestone, iron, gold, lapis, glowstone, redstone, sand, diamond and emerald right now. This plan reuses those IDs and adds no new item for them.
- Deepdelve and the rings (0-60, 60-150, 150-300, 300+) come from `docs/plans/skill-areas.md`. Its earlier ore names (Crystal Ore, Ember Ore) are folded into the chain below (see section 5, choice C).

## 2. The chain: 8 tiers, each made from or needing the one before

Rule: every new metal is smelted from the metal before it, or its ore needs the pick (or fuel) of the tier before it. Tier 0 is the Wood armour set from #463 (no stats yet). Pick multiplier is `2 x tier` (`SPEED_PER_TIER`), so tier 8 is 16x.

| Tier | Metal | Made from (furnace, fuel = coal unless noted) | Ore and where | Pick that breaks it | Mining gate | Pick speed | Armour set and theme | Signature perk |
|---|---|---|---|---|---|---|---|---|
| 1 | Wood | Nothing. Coal Lump is the fuel every later tier uses | Coal Ore, surface seams and cliff faces, ring 0 | Wood pick | 0 | 2x | Wood set (tier 0 armour, #463, no stats yet): helmet, chestplate, leggings, boots, Twine Belt, Bark Gloves | Hearth Warmth: stamina refills 10% faster beside a lit lamp |
| 2 | Stone | Nothing new. Stone pick is made from Cobblestone and wood | Iron Ore, stone bands in hills, ring 0-1 | Stone pick | 5 | 4x | Slate Mail: grey-blue slate plates, sits over the wood set | Steady Hand: no break-speed loss on a missed swing |
| 3 | Iron | Iron Ingot (Iron Ore, coal) | Gold Ore in gallery walls, ring 1 Iron Galleries. Gives Gold Ingot | Iron pick | 10 | 6x | Forgeplate: iron rivets, warm tin lacquer | Double Ore +4% (the existing Mining perk) |
| 4 | Sunbrass (bridge) | **2 Iron Ingot + 1 Gold Ingot**, alloy, coal fuel. Uses the tier 3 metals | Nothing mined. Made at the forge | Sunbrass pick (made from Sunbrass Ingot) mines Lapis Ore | 15 | 8x | Sunbrass Harness: brass and gold, the Orvale sunset palette | Dusk Shine: Double Ore +6% between dusk and dawn |
| 5 | Azure Steel | **1 Iron Ingot + 1 Lapis Gem**, fuelled with **Sunbrass Ingot** (not coal). Needs tier 4 to refine | Lapis Ore in cave lakes, ring 2 Gilded Deeps. Mined with the Sunbrass pick | Azure pick (made from Azure Steel) mines Glowstone | 20 | 10x | Azure Plate: blue-purple shade, never black | Deep Tint: ore veins show through stone at 12 blocks |
| 6 | Glow Steel | **1 Azure Steel Ingot + 1 Glowstone Dust**, fuelled with Sunbrass. Needs tier 5 | Glowstone in Deepdelve ledges, which give the light. Mined with the Azure pick | Glow Steel pick mines Diamond | 25 | 12x | Glow Steel Mantle: glows faintly, lantern light | Lantern Pack: gear adds a light radius for the cave |
| 7 | Rime Diamond | **1 Glow Steel Ingot + 1 Diamond Gem**, cold-forged at a workbench (no furnace). Needs tier 6 | Diamond Ore on the Deepdelve floor, ring 2. Mined with the Glow Steel pick | Rime pick mines Emerald | 30 | 14x | Rimecrystal: pale ice-blue plates | Frost Edge: ore breaks 10% faster in a cold season |
| 8 | Verdant | **1 Rime Diamond Ingot + 1 Emerald**, furnace, Rime fuel. Needs tier 7 | Emerald Ore on far ledges, ring 3 (300+) Far Deeps. Mined with the Rime pick | Verdant pick (top tier) | 40 | 16x | Verdant Mantle: green and gold, moss stitch | Grove Mend: slow regeneration while standing in grass |

### How each step connects (what Nate asked for)

- **1 to 2:** The stone pick needs cobblestone and wood. Iron Ore needs that pick.
- **2 to 3:** Iron Ingot is the first metal. Gold Ore is found with the iron pick.
- **3 to 4:** Sunbrass is a gold and iron alloy, so it bridges straight from iron. It is the first tier where the furnace's fuel changes.
- **4 to 5:** Azure Steel is iron (tier 3) plus lapis, and it is refined with Sunbrass as fuel. The Sunbrass pick is the only tool that breaks lapis.
- **5 to 6:** Glow Steel is Azure Steel plus glowstone. The Azure pick is the only tool that breaks glowstone.
- **6 to 7:** Rime Diamond is Glow Steel plus diamond. The Glow Steel pick is the only tool that breaks diamond.
- **7 to 8:** Verdant is Rime Diamond plus emerald. The Rime pick is the only tool that breaks emerald.

So every ore is broken by the pick one tier below it, and every ingot is made from the metal one tier below it, plus its own ore or a lower-tier metal.

Notes:

- Alloys are now the spine of the chain (tiers 4 to 8), not an option. Choice A below changes that.
- Tier 0 (wood armour) is the only piece with no tier above it. Its IDs are reused from #463, not renamed.
- Gates are soft (Mining level limits rolls, not walls). The pick tier still decides whether a block breaks at all.
- Every recipe ingredient needs a drop source (`docs/pitfalls/items-and-recipes.md`). The table names one for each.

## 3. Implementation stages (after approval only)

1. **IDs and items.** Register the five new ores, ingots and picks in `catalog.rs` and `gameplay/data.rs`. Coordinate with the Mining thread on IDs first (it owns the coal to emerald rows).
2. **Breaking.** Extend `Held.tier` to 8. Add one `Tool` tier table to `breaking.rs`. Keep `SPEED_PER_TIER` as the formula. Test: a tier 4 pick breaks Sunbrass at 8x and cannot break Azure Steel ore.
3. **Worldgen (engine-safe).** Ore placement goes in `areas/mining.rs`, sampled from the seed only. Caves for tiers 5 to 8 need Nate's OK (open choice D). Digests for seeds 7, 2026 and 1 change; report the diff.
4. **Recipes and drops.** Smelt and alloy recipes in `hub/recipes.rs`; ore yield rows in `gameplay/loot.rs`, rarity rows in `rarity.rs`.
5. **Armour and perks.** Four pieces per set, stats in `gameplay/data.rs`, signature perk in `buttons/perks.rs`. Set bonus only if choice B says yes.
6. **Icons and look.** Flat palette per ore (no textures), one speck colour per ore. Captures: a tool and armour strip on the Hearthbook Crafting page, and one cave capture per ring. PC GPU check after merge.

## 4. Acceptance (for each stage)

- `cargo test --release -p terrane_core` and `-p orvale_core` pass. Boundary guard passes (no game names in `terrane_core`).
- Test: no ore rolls below its gate; every recipe ingredient has a drop source.
- Digests for seeds 7, 2026 and 1 reported in the PR when worldgen changes.
- Not verified yet: none of this is built, rendered or seen in game. Gate numbers are placeholders until Nate tunes them.

## 5. Choices (picks recorded 7 Dec)

Nate said the chain "looks great", which approves the chain. A to E were not answered one by one, so the picks below are my recommendations, applied as defaults. Nate can change any of them.

- **A. Alloys.** Yes. Tiers 4 to 8 are alloys (see section 2).
- **B. Set bonus.** Two-piece bonus on each set. Not built yet.
- **C. Tier count.** Eight tiers, with Glow Steel and Verdant as tiers 6 and 8. Ember Ore and Crystal Ore from skill-areas are folded into Verdant and Rime Diamond.
- **D. Caves.** Still needs Nate's explicit OK. Tiers 5 to 8 worldgen stays off until he says yes.
- **E. Signature perks.** The one-line perks in the table are the first pass, kept as is.

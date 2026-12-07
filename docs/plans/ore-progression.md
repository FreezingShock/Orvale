# Ore and gear progression chain (draft for Nate)

Status: **proposal, not approved.** Nothing in code changes until Nate picks the open choices in section 5.
Owner thread: "Design the ore and gear progression chain" (7 Dec 2026).

## 1. What exists today (verified in code, 7 Dec)

- Pick tiers: wood, stone, iron. Break speed is `SPEED_PER_TIER` (2.0) times the tier number: 2x, 4x, 6x (`crates/orvale_core/src/breaking.rs`).
- Ore gates use pick tier only: coal needs a wood pick, iron ore a stone pick, gold ore an iron pick (`breaking.rs`, `blocks.rs`).
- Armour: four slots (helmet, chestplate, leggings, boots) with no material tiers and no set bonus (`gameplay/item.rs`, the `Armour` enum).
- Mining perk: +4% Double Ore Chance (`buttons/perks.rs`, #325). Button levels run to 50 (`docs/plans/skill-stats.md`).
- Mining thread registers coal, cobblestone, iron, gold, lapis, glowstone, redstone, sand, diamond and emerald right now. This plan reuses those IDs and adds no new item for them.
- Deepdelve and the rings (0-60, 60-150, 150-300, 300+) come from `docs/plans/skill-areas.md`. Its earlier ore names (Crystal Ore, Ember Ore) are folded into the chain below (see section 5, choice C).

## 2. The chain: 8 tiers

Tiers 1 to 3 are the three that exist. Tiers 4 to 8 are new. Pick multiplier is `2 x tier`, so the existing formula extends with no new rule.

| Tier | Name (material) | Ore and where found | Ring / Deepdelve | Mining gate | Refine | Pick speed | Armour set and theme | Signature perk |
|---|---|---|---|---|---|---|---|---|
| 1 | Wood | Coal Ore (exists). Shallow seams on the surface and cliff faces | Ring 0, plaza edge | 0 | Coal lump fuels the furnace | 2x | **Wood set** (placeholder from #463, reuses its IDs; it is treated as tier 0 with no stats yet): helmet, chestplate, leggings, boots, plus Twine Belt and Bark Gloves | Hearth Warmth: stamina refills 10% faster beside a lit lamp |
| 2 | Stone | Iron Ore (exists). Stone bands in hills | Ring 0-1 | 5 | Smelt Iron Ore with coal into Iron Ingot | 4x | **Slate Mail**: grey-blue slate plates | Steady Hand: no break-speed loss on a missed swing |
| 3 | Iron | Gold Nugget (exists, Gold Ore) in gallery walls | Ring 1, Iron Galleries (cave) | 10 | Smelt Gold Ore into Gold Ingot | 6x | **Forgeplate**: iron rivets, warm tin lacquer | Double Ore +4% (the existing Mining perk, stacks with tier) |
| 4 | Sunbrass (new) | Sunbrass Ore, dusk-coloured speck. Veins by the sunset cliffs | Ring 1-2 (60-150) | 15 | Smelt with coal into Sunbrass Ingot | 8x | **Sunbrass Harness**: brass and gold, the Orvale sunset palette | Dusk Shine: Double Ore +6% between dusk and dawn |
| 5 | Azure Steel (new alloy) | Lapis (exists) in cave lakes | Ring 2 (150-300), Gilded Deeps | 20 | **Alloy:** 1 Iron Ingot + 1 Lapis in the furnace, then 1 coal | 10x | **Azure Plate**: blue-purple shade, never black | Deep Tint: ore veins show through stone at 12 blocks |
| 6 | Glowsteel (new alloy) | Glowstone (exists) in Deepdelve walls, which give the light | Ring 2, Deepdelve ledges | 25 | **Alloy:** 1 Iron Ingot + 1 Glowstone Dust, furnace | 12x | **Glowsteel Mantle**: glows faintly, lantern light | Lantern Pack: carry light for the cave; gear adds a light radius |
| 7 | Rime Diamond (diamond, existing ore) | Diamond (exists) on the Deepdelve floor | Ring 2, Deepdelve floor | 30 | Cut at a Workbench into a Diamond Gem | 14x | **Rimecrystal**: pale ice-blue plates | Frost Edge: break time on ore is 10% lower in a cold season |
| 8 | Verdant (emerald, existing ore) | Emerald (exists) on far ledges. Mining faces | Ring 3 (300+), Far Deeps grid | 40 | Smelt into Verdant Ingot with a Crystal (from tier 7) | 16x | **Verdant Mantle**: green and gold, moss stitch | Grove Mend: slow regeneration while standing in grass |

Notes on the chain:

- **Shape.** Each tier is one new pick and one new armour set. Tiers 2 and 3 keep the existing items. Tiers 4 to 8 add 5 ores, 5 ingots, 5 picks and 5 armour sets, which is 20 gear items plus ores.
- **Gates are soft.** A low Mining level limits what a zone gives (rolls, not walls), as the skill-areas plan sets out. The pick tier still gates whether a block breaks at all.
- **Alloys** (tiers 5 and 6 only) are the one new refine step. Without alloys, tier 5 becomes a plain ore and tier 6 a plain ore too (choice A).
- **Tier 0.** The Wood armour set from PR #463 (helmet, chestplate, leggings, boots, plus a Twine Belt and Bark Gloves, no stats yet) is tier 0. Its IDs are reused, not renamed. Tier 1 in the table is the pick tier, so the wood armour sits one step below it.
- **Armour** has no set bonus yet. Each signature perk is the set's one-piece effect. A two-piece set bonus is an open choice (choice B).
- Every recipe ingredient needs a drop source, per `docs/pitfalls/items-and-recipes.md`. The table above names one for each.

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

## 5. Open choices for Nate

- **A. Alloys.** Yes (tiers 5 and 6 need an iron-based alloy, my recommendation: it gives the chain its middle steps and uses lapis and glowstone) or no (plain ores, fewer steps).
- **B. Set bonus.** Two-piece bonus on each set (recommended, it makes a full set worth wearing) or perk per piece only.
- **C. Tier count and names.** Eight tiers (this draft) or six (drop Glowsteel and Verdant, keep Rime Diamond as the top). Ember Ore and Crystal Ore from skill-areas are folded into Verdant and Rime Diamond. Say if you want them back as separate ores.
- **D. Caves.** Tiers 5 to 8 need caves, which do not exist yet and change every seed's digest. Caves are parked until you OK them.
- **E. Signature perks.** The one-line perks above are my first pass. Pick which to keep or swap.

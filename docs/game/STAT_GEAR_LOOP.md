# Stat and gear loop

Status: proposed, direction approved by Nate on 3 Dec 2026. Numbers are placeholders for the balance pass.
Design only. No engine code. The interactive version is the Artifact "Stat and Gear Loop"; this file is the repo copy.

## The loop in one line

A press yields resources and XP. Resources become gear. Gear raises stat levels. Higher levels make the next press
pay more and open richer ground nearby, which yields more resources. The loop runs on one button.

Four rules follow from it:

- **One button.** Every action is a press on a timing ring. The game rewards timing, not speed.
- **Every action trains a family.** Chop trains Oak, Mine trains Iron, and so on.
- **Gear multiplies, it does not replace.** A better axe makes Oak levels count for more.
- **Nothing is lost to death.** Chill sends you home to rest. That is the only penalty.

## Loops

### Core: seconds

A ring closes on a target in about one second. Press when it meets the bright band.

| Result | Yield | XP | Streak |
| --- | --- | --- | --- |
| Perfect (inner band, ±3 px) | ×2 | ×2 | Adds one |
| Good (outer band, ±9 px) | ×1 | ×1 | Holds |
| Miss | ×0.5 | ×1 | Resets |

- Streak: each Perfect in a row adds 5% XP, up to +50%.
- Pace: one button, no held keys. Ring length is 0.8 to 1.6 s. Auto-press always returns Good and never Perfect, for hand strain.
- Chill is the cozy health meter. Cold, wet, night, thorns and fights raise it. A full meter sends you to the nearest
  hearth to rest, and you lose your streak. Nothing else.

### Middle: about an hour

Each area has four richness tiers. A tier opens when a family reaches a level. Tiers sit in rings around the village,
each about three minutes' walk from the last.

| Tier | From spawn | What is there | Opened by |
| --- | --- | --- | --- |
| 1 | 60 to 150 blocks | Oak trees, honey patches, shallow ore | Start |
| 2 | 150 to 300 blocks | Old Oak (60 HP, Heartwood), the deep cove | Grain 20 or Depth 10 |
| 3 | 300 to 450 blocks | Ancient oaks, ridge layer two, gem veins | Strata 15 and Ember 25 |
| 4 | The seven landmarks, about 600 blocks | One boss per landmark | Tier 3 done, and a tier 3 tool |

Tier 1 starts past the 56-block tree clearing around the village (`docs/game/VILLAGE.md`). Tier 4 is the first
ring of landmarks (`docs/game/GAME.md` puts them about 600 blocks out). Check these distances against the seed
generator before tuning.

### Long: days

Five village buildings, each costing materials from at least two families:

| Building | Unlocks | Costs |
| --- | --- | --- |
| Smithy | Tier 2 reforges | Iron bars, Gem Dust |
| Kiln | Fire batches | Clay, Sap |
| Tavern | Lull cap to 10 hours | Honeycomb, Topaz |
| Well | Mend range | Iron, Dew |
| Barn | Storage | Oak Logs, Wool |

Seven landmarks each hold one guardian. Defeating it once per world drops Heirloom materials, which open two-slot reforges.

### Seasons: weeks

A season runs for about a month of play (to tune). It ends at a harvest festival: family levels drop to a floor of 10,
gear and village stay. You earn one Heirloom Seed per 10 levels above 20, summed across all 50 stats. Seeds buy
permanent perks: a higher start level, a second prefix slot, earlier tier unlocks, or a higher Lull cap.
Each season adds one new landmark boss or one new area, so a repeat does not feel like a chore.

## Systems and how they feed each other

Eight systems, fourteen links:

- Actions → Resources: each press yields a resource.
- Actions → Stats: each press gives XP to one family.
- Stats → Actions: stat levels set press power and crit.
- Resources → Gear: crafts and reforges use resources.
- Gear → Stats: gear adds to family stats.
- Stats → Areas: stat levels open richer tiers.
- Areas → Resources: new nodes give new materials.
- Resources → Village: upgrades cost resources.
- Village → Gear: the smithy and kiln unlock recipes.
- Village → Stats: hearths speed up training.
- Bosses → Gear: Heirloom materials for reforges.
- Areas → Bosses: each landmark holds one boss.
- Seasons → Stats: reset to a floor, keep perks.
- Stats → Seasons: levels set the Heirloom Seeds.

## Gear layers

- **Tools and weapons**, one per action. Oak Axe (Chop, power 4, custom: Annual cap to 25%). Iron Pickaxe (Mine, power 3,
  custom: shows vein size). Honey Sickle (Forage, +2 Nectar). Pearl Rod (Fish, +2% Cast and Bite). Ember Blade
  (Fight, +2 s Ember). Clay Paddle (Craft, +1 Fire).
- **Armour**, three pieces. Hearth Cloak (+4% Warmth), Mossweave Vest (+4 Padding, +1 Stone), Lantern Boots (Mend
  near lanterns). Autumn Set (all three) raises the Lull cap to 12 hours.
- **Accessories**, two slots, custom effects. Seedling Charm (every 10th chop plants a sapling). Gem Locket (5% of
  Perfect presses drop a Gem Shard). Pearl Ring (a catch refills the Cast band). Moth Lantern (at night, doubles Shade
  while it burns).
- **Reforges.** Pay Gem Dust and three of the item's base material to reroll its prefix. Each prefix boosts one stat.
  Its value scales with tier. Items have one prefix slot; Heirloom items have two. Lock keeps one roll for a Gem Dust fee.

| Prefix | Boosts | Tier 1 | Tier 3 | Weight |
| --- | --- | --- | --- | --- |
| Swift | Grain (and Hardness for mining tools) | +15% action speed | +30% action speed | 14 |
| Keen | Knot | +4% Perfect chance | +8% Perfect chance | 12 |
| Lucky | Amethyst | +2% rare drops | +4% rare drops | 12 |
| Hearty | Padding | +6 Chill buffer | +12 Chill buffer | 10 |
| Thrifty | Rivet | Reforge costs 1 less Gem Dust | Reforge costs 2 less Gem Dust | 10 |
| Mossy | Mend | +1 Chill recovered per second near a hearth | +2 Chill per second | 10 |
| Sunlit | Bloom | Patches regrow 10% faster | Patches regrow 20% faster | 10 |
| Gilded | Topaz | +10% coin chance | +20% coin chance | 8 |
| Quick | Bite | Bites come 6% sooner | Bites come 12% sooner | 8 |

## Stats: 50 in 8 families

Each family is a material line, trained by one action. Gems are trained by any press. A stat levels from 1 to 99 on
XP. Gear adds to it. Its effect text scales with its level. No two effects are the same.

| Family | Material theme | Trained by | Stats |
| --- | --- | --- | --- |
| Oak | Wood and bark | Chop | 7 |
| Iron | Ore and metal bars | Mine | 7 |
| Honey | Flowers and comb | Forage | 6 |
| Pearl | Sea, shell and tide | Fish | 6 |
| Elements | Ember, frost, spark, gale, stone, tide, shade | Fight | 7 |
| Clay | Kiln and glaze | Craft | 6 |
| Gems | Amethyst, ruby, sapphire, emerald, topaz, opal | Any press | 6 |
| Wool | Hearth and comfort | Rest and the hearth | 5 |

| # | Stat | Family | Effect | Trained by |
| --- | --- | --- | --- | --- |
| 1 | **Grain** | Oak | +1% chop power per level. The base that other chop bonuses multiply. | Chop |
| 2 | **Sap** | Oak | +1% chance per level that a chop drops one bonus Oak Log. *Overlaps Heartwood.* Same lever as Heartwood, since both add logs. Keep Sap for common logs and Heartwood for rare ones, or merge them. | Chop |
| 3 | **Heartwood** | Oak | Chance per chop of Heartwood, the rare log that tier 3 tools need. *Overlaps Sap.* | Chop |
| 4 | **Acorn** | Oak | Every 10th chop drops an Acorn. Plant one and a tree regrows in about 4 minutes. | Chop |
| 5 | **Knot** | Oak | +0.5% chance per level that a press is Perfect. Pairs with Ruby on purpose: Knot is crit chance and Ruby is crit damage. | Chop |
| 6 | **Canopy** | Oak | Each chop also hits the nearest tree for 25% power, rising 5% per 10 levels. | Chop |
| 7 | **Annual** | Oak | Each chop in a row on the same trunk adds +2% power, up to +20%. Moving resets it. *Overlaps Schooling.* A streak bonus, the same pattern as Schooling. Both should use one shared streak rule. | Chop |
| 8 | **Hardness** | Iron | +1% mining power per level. Some levels unlock harder rock that needs it. | Mine |
| 9 | **Lode** | Iron | +1% ore per press per level. | Mine |
| 10 | **Vein** | Iron | Chance that an ore node also yields the next node in its vein. | Mine |
| 11 | **Slag** | Iron | Chance that smelting returns one bonus bar. Smelting never wastes ore. | Mine and smelt |
| 12 | **Gleam** | Iron | Ore nodes within 30 blocks glow through walls and show on the map. Helps the player find richer nodes, so it is a map stat as well as a mining stat. | Mine |
| 13 | **Strata** | Iron | Every 5 levels opens one deeper layer of a ridge, with richer nodes inside it. *Overlaps Depth.* Same pattern as Depth: a level gate that opens a deeper place. Decide whether the two are one system. | Mine |
| 14 | **Rivet** | Iron | Reforges cost 1 less Gem Dust per 10 levels. A cross-family economy stat. It is the only Iron stat that does not touch an action. | Mine and smelt |
| 15 | **Nectar** | Honey | +1% forage yield per level. | Forage |
| 16 | **Bloom** | Honey | Forage patches regrow 2% faster per level. | Forage |
| 17 | **Comb** | Honey | Chance per forage of a Honeycomb, the base for Wool balms. | Forage |
| 18 | **Clover** | Honey | Chance per forage of a Wild Seed, which unlocks a village decoration. | Forage |
| 19 | **Dew** | Honey | Forage from dawn to mid-morning also yields Dew, a glaze material. Makes the morning a real choice, which is a time-of-day mechanic. | Forage |
| 20 | **Thorn** | Honey | Thorn bushes add no Chill. *Too small.* Small, and a player may never notice it. Fold it into Warmth or make it bigger. | Forage |
| 21 | **Cast** | Pearl | The fishing timing band is 1% wider per level. | Fish |
| 22 | **Bite** | Pearl | Waits between bites are 2% shorter per level. | Fish |
| 23 | **Lure** | Pearl | Chance per catch to move the fish up one rarity tier. | Fish |
| 24 | **Nacre** | Pearl | Chance per catch of Nacre, the shell that glaze recipes need. | Fish |
| 25 | **Depth** | Pearl | Every 10 levels opens a deeper cove spot with bigger catches. *Overlaps Strata.* Same pattern as Strata. | Fish |
| 26 | **Schooling** | Pearl | Each catch of the same species in a row adds +3%, up to +15%. *Overlaps Annual.* Same streak shape as Annual. | Fish |
| 27 | **Ember** | Elements | Hits set a foe burning: 1 damage per second for 3 seconds, plus 0.2 s per level. | Fight |
| 28 | **Frost** | Elements | Hits slow the foe by 5% per level, up to 50%. | Fight |
| 29 | **Spark** | Elements | Each hit jumps to the nearest other foe for 30% of its damage. | Fight |
| 30 | **Gale** | Elements | Knockback grows 1 block per 5 levels. Dodge chance rises 0.5% per level. Two effects on one stat. Check that it still reads as one idea. | Fight |
| 31 | **Stone** | Elements | Each hit that reaches you adds 1 less Chill per 10 levels. | Fight |
| 32 | **Tide** | Elements | Each hit you land clears 1 Chill per 10 levels. | Fight |
| 33 | **Shade** | Elements | Attacks in shade or at night deal +1% damage per level. Blue-purple shade is the look's own colour, so the mechanic and the art agree. | Fight |
| 34 | **Fire** | Clay | Every 15 levels, a kiln batch makes one extra item. *Overlaps Mold.* Mold also adds extra output. Pick one lever for extra items. | Craft |
| 35 | **Wedge** | Clay | The craft timing ring stays open 2% longer per level. *Too small.* Barely visible. Players may not feel it as progress. Fold it into Fire or give it a clear effect. | Craft |
| 36 | **Glaze** | Clay | +1% per level that a reforge roll is Fine or better. | Craft |
| 37 | **Mold** | Clay | Chance that a craft makes a second copy. *Overlaps Fire.* | Craft |
| 38 | **Throw** | Clay | Crafted tools start with one free reforge roll per 25 levels. *Too small.* Hard to read. It needs a clear tooltip, or it should be cut. | Craft |
| 39 | **Patina** | Clay | Tools gain 1% power per 100 uses, up to +10%. A long sink for old favourites. | Any tool use |
| 40 | **Amethyst** | Gems | +0.5% chance per level of rare drops in every action. | Any press |
| 41 | **Ruby** | Gems | Perfect presses yield 2% more per level, on top of their double. | Any press |
| 42 | **Sapphire** | Gems | +0.5% XP to every stat per level, capped at +25%. *Needs a cap.* Global XP is the easiest stat to overstack. The cap is the only thing holding it back. | Any press |
| 43 | **Emerald** | Gems | Chance per press of Gem Dust, which every reforge needs. | Any press |
| 44 | **Topaz** | Gems | Chance per press of a Topaz coin, the village's money. | Any press |
| 45 | **Opal** | Gems | Chance per press to repeat its yield at half strength. | Any press |
| 46 | **Warmth** | Wool | Chill from cold, wet and night is 1% less per level. *Overlaps Padding.* Padding also cuts Chill. Keep Warmth for the world and Padding for your own buffer. | Time outdoors |
| 47 | **Padding** | Wool | Adds 2 Chill of buffer per level before a rest is forced. *Overlaps Warmth.* | Being hurt |
| 48 | **Mend** | Wool | Chill recovers passively while you stand near a hearth or a lantern. | Resting near a hearth |
| 49 | **Hearth** | Wool | Stats train 1% faster per level within 20 blocks of a lit hearth. | Resting near a hearth |
| 50 | **Lull** | Wool | While you rest or are away, stats earn idle XP at up to 25% of their rate, capped at 8 hours. *Needs a cap.* Idle gain is the biggest risk. It can turn the game into leave-it-running. Keep the cap low and tune it. | Rest or away |

## Weak spots and overlaps

Merge candidates: Sap and Heartwood (both add logs); Strata and Depth (both are level gates); Annual and Schooling
(both are streak bonuses, so give them one shared streak rule); Fire and Mold (both add output); Warmth and Padding
(both cut Chill).

Too small to notice: Thorn, Wedge, Throw.

Risks to cap: Sapphire (global XP, easiest to overstack; keep the +25% cap). Lull (idle XP can turn the game into
leave-it-running; keep the 8-hour cap). The reforge chase (show a preview before each roll, and allow a locked prefix).

Swift at tier 1 is too small to feel. It adds 15% to a 4-power axe, and on a 24 HP tree that saves one press.
Show the saving in seconds per tree in the reforge preview, and test the roll on the 60 HP Old Oak.

## Worked example: oak to Swift Axe

1. Find an oak in the Grove (tier 1, about 60 blocks out). It has 24 HP.
2. Chop with bare hands. Power 1 × (1 + 10% Grain) = 1.1 per press, so 22 presses. Each Perfect gives two Oak Logs and double XP into Grain, Knot and Annual.
3. Craft an Oak Axe at the workbench: 8 Oak Logs and 2 Sap. Power 4 × 1.1 = 4.4, so 6 presses.
4. Reforge: 1 Gem Dust and 3 Oak Logs. The roll lands on Swift (+15% action speed). Power 4 × 1.25 = 5.0, so 5 presses.
5. Feed back: each chop trains Grain. At Grain 20, the Old Grove (tier 2, 60 HP trees, Heartwood) opens.

Crits are left out of the press counts. At 1.5 presses a second, the axe takes about 4 s per tree and the Swift axe about 3.3 s.

## Lock first, decide later

Lock first:

1. The eight families and their actions.
2. The six core actions and the press rule.
3. The Oak chain, from tree to Swift Axe to Grain.

Still open: season length and what a season adds; Chill numbers, and whether Chill sits beside HP or replaces it;
ring length and whether Auto-press is on by default; which landmark holds which boss, and the exact tier distances;
which overlaps are merged and which are cut.

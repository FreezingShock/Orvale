# Skill stats: the full roster

Status: plan, decided on the model (Nate, 5 Dec 2026: "stats are grouped by skill, 6 skills, with tons of stats inside each
skill, better stats than the proposed ones, with art and custom text for each"). Numbers are placeholders for the balance pass.
No code. Supersedes the stat parts of `docs/plans/systems-mechanics.md` (decision D1) and `docs/game/STAT_GEAR_LOOP.md` on PR #95.
Decision record: `memory/decisions/2026-12-05-skill-stat-model.md`.

Base: `origin/main` at d2b9102 (#332). The button line (#285, #325) is the live base.

---

## 1. The model in one screen

- **Six skills**, in button order: Farming, Foraging, Mining, Combat, Fishing, General. Each skill has **12 stats**: 72 in total.
- **Each skill's first stat is its primary.** Primaries are the six button stats already in code: Grain (Farming), Knot
  (Foraging), Hardness (Mining), Ruby (Combat), Pearl (Fishing), Sapphire (General). A press gains its primary and spends the
  previous button's primary (the chain in `docs/game/BUTTONS.md`). A primary has a currency count (what the chain spends)
  and a level (what its effect reads).
- **The other 11 stats in a skill are trained by doing things**, not by pressing a button. Each names its training source:
  a harvest, a trunk chopped, a catch, a kill, a craft. One trigger is one event: one crop harvested, one trunk broken,
  one fish landed.
- **Every stat has a level from 0 to 20.** Its effect is linear per level unless the row says "step" (a jump at a level).
  Each row gives the effect per level and the value at 20.
- **Stat level n needs 10 × n × (n + 1) / 2 XP** (placeholder). Level 20 is 2,100 XP. Each training trigger gives 1 XP
  unless the row says otherwise.
- **Stat XP and skill XP stay separate**, as in #325. A stat does not change a skill's level, and a skill level does not
  change a stat. Hearth XP (#325, 10 per skill level) is unchanged.
- **Stats never change attributes.** Health, Speed, Strength, Defense, Luck and Reach (`buttons::Attribute`) come from gear and
  level. A stat can change how an attribute acts in a fight or a break, but the attribute's base number stays put.
- **Every stat has** a name, a training source, an effect, a numbers line, an icon, and one line of flavour text. The rows
  below are the full set.

### Design rules for the roster (what makes these better)

1. **Each stat does one thing it can be seen doing.** Most rows say where you see it: a yield, a speed, a drop, a glint, a count.
2. **No two stats do the same job in one skill.** Overlaps with the older list are merged or cut (section 5).
3. **Conditions are allowed, and get a row of their own.** Season, time of day, a tier, a kill count. Conditions make the
   stat feel earned.
4. **Trade-offs, not just bigger numbers.** Quiet Step is a fight you do not have to take. Winter Trade makes fish slower
   and better. Glow Sense only works where the glow stone is.
5. **Every stat has a reason to exist in a season or a biome.** That ties each skill to the calendar (section 4).
6. **Flavour is short, dry, warm.** Every stat has one line. Nothing is a joke that needs context.

### Icon style for all 72

- **16 by 16 pixels, flat colour, no texture, no outline thicker than one pixel.** This is the Orvale look in icon form.
- **Palette only:** rust, ochre, gold, moss, plum, dusk blue, cream, and blue-purple for shade. Never black. Shadow pixels are blue-purple.
- **One object per icon,** centred, with the skill's colour as its main accent. Skill colours: Farming gold, Foraging moss,
  Mining dusk blue, Combat rust, Fishing teal-blue, General cream.
- **Each row's icon is described by its object and its colour**, so an artist or the icon generator can draw it.
- **Icons are small fine-voxel models in the sprite system**, rendered flat, the same as the item icons in `item-models`.

---

## 2. Farming (primary Grain)

Trained mainly by crops and the tilled soil. Crop rules are in `docs/plans/systems-mechanics.md` 4.2.

| # | Stat | Trained by | Effect (per level, value at 20) | Icon | Flavour |
| --- | --- | --- | --- | --- | --- |
| 1 | **Grain** (primary) | Farming presses (each press is one trigger) | Each level: +1% crop yield on harvest. At 20: +20% | Bound wheat sheaf, gold stalks, ochre tie, plum shade | "Every sheaf is a promise you kept to the soil." |
| 2 | **Furrow** | Tilling soil with a hoe | Tilled cells grow crops 2% faster per level. At 20: +40% | Three cut rows, dark brown furrows, light lip on each | "The straight ones are the ones you dug at dawn." |
| 3 | **Open Hand** | Planting seeds | Each level: 1% chance a planted seed is not used up. At 20: 20% | Open palm, a single seed on the palm, cream and rust | "A good hand gives back what it takes." |
| 4 | **Hothouse** | Harvesting ripe crops | Winter growth: +2.5% of normal speed per level. At 20: crops grow at half speed in Winter. Step: none | Glass cloche over a sprout, a small sun dot in its top | "Glass and patience keep the cold out for a while." |
| 5 | **Scarecrow** | Crops the rabbits did not reach (any harvest) | Each level: rabbits are 2% less likely to eat a ripe crop. At 20: 40% less | Straw figure with a hat, orange shirt, dusk blue sky behind | "He looks busy. The rabbits believe him." |
| 6 | **Wheat Lore** | Harvesting Wheat | Each level: +1% Wheat yield. Step at 10: one extra Wheat in 1 of every 5 harvests | Single wheat ear, gold, with a plum tick mark | "You know its moods. It knows yours." |
| 7 | **Turnip Lore** | Harvesting Turnip | Each level: +1% Turnip yield. Step at 10: one extra Turnip in 1 of every 5 harvests | White turnip top with a moss root, cream and moss | "Round things are easy to count, if you count them." |
| 8 | **Pumpkin Lore** | Harvesting Pumpkin | Each level: +1% Pumpkin yield. Step at 10: one extra Pumpkin in 1 of every 5 harvests | Small pumpkin, orange, with a crooked stem in moss | "The big ones come from the small ones you did not give up on." |
| 9 | **Mulch** | Harvesting ripe crops | Autumn growth: starts at half speed, rises by 2.5% of normal speed per level to full speed at 20 | Heap of brown leaves in a basket, rust and ochre | "Last year's leaves are this year's soil." |
| 10 | **Scythe Rhythm** | Harvesting ripe crops | Harvest hold time: 0.02 s less per level. At 20: 0.4 s less, down to 0.1 s minimum | Curved blade on a wooden handle, cream blade, rust grip | "Long strokes, no wasted grain." |
| 11 | **Companion Planting** | Planting a crop beside a different crop kind | Each level: a crop next to a different kind yields 1% more. At 20: +20% | Two sprouts touching, one gold and one moss | "Turnips like company, and so do you." |
| 12 | **Field Notes** (XP) | Any Farming XP | Each level: +1% Farming XP. At 20: +20% | Small open book with a wheat sprig as a bookmark, cream pages | "Write down what worked, then do it again." |

---

## 3. Foraging (primary Knot)

Trained by trees, leaves, the forest floor and the seasons. Trunks and leaves are the first sources.

| # | Stat | Trained by | Effect (per level, value at 20) | Icon | Flavour |
| --- | --- | --- | --- | --- | --- |
| 1 | **Knot** (primary) | Foraging presses | Each press: 1% chance per level of a second Knot. At 20: 20% | Rope knot around a short stick, tan rope, moss stick | "Every tie holds, if you make it right." |
| 2 | **Sap Tap** | Breaking a trunk | Each level: +1% chance that a trunk gives Sap (base is 1 in 4). At 20: +20% | Wooden spout with one amber drop, rust spout, amber drop | "The tree gives more to the one who asks twice." |
| 3 | **Log Splitter** | Breaking a trunk | Each level: +1% Double Log chance, on top of the perk. At 20: +20% | Axe split across a log, cream split face, rust axe head | "Two halves, one swing, twice the wood." |
| 4 | **Canopy Walk** | Breaking leaves | Each level: +0.5% chance a leaf gives a sapling. At 20: +10% | Leaf with a small green sprout, moss and gold | "Every leaf is a maybe." |
| 5 | **Bark Lore** | Breaking wood | Each level: wood breaks 1% faster. At 20: 20% faster. Stacks with the Foraging Speed perk | Ringed log cross-section, cream rings, rust edge | "Read the rings and the axe finds its own line." |
| 6 | **Mushroom Sense** | Gathering flowers and mushrooms | Glint radius 2 blocks at level 5, +1 block per 5 levels after. At 20: 5 blocks | Small mushroom with a white sparkle, plum cap, cream spots | "The forest keeps its best things low to the ground." |
| 7 | **Seasonal Gather** | Foraging presses in Autumn | Each 5 levels: +5% Foraging yield in Autumn. At 20: +20% in Autumn only. Step at 5: first +5% | Woven basket with a single gold leaf, rust basket | "Autumn is a generous month." |
| 8 | **Twig Gather** | Breaking leaves | Each level: +2% chance a leaf gives a Stick. At 20: +40% | Two crossed twigs, moss and rust | "Small things add up to a lantern." |
| 9 | **Replant** | Breaking a trunk | Each level: 5% chance a sapling is set on the stump. At 20: certain | Stump with a green sprout, rust ring on the stump | "Take one, leave one." |
| 10 | **Comb Sense** | Gathering honey patches | Each 4 levels: +1 Honey. At 20: +5 Honey per patch | Honeycomb hexagons, gold fill, one cell with a drop | "A polite forager does not bother the bees." |
| 11 | **Dusk Forager** | Foraging at dawn or dusk (sky hour) | Step at 5: +1 Knot per press at dawn and dusk. Each 5 levels after: +1 more | Small lantern glowing in a dusk-blue sky, gold flame | "Some things only show in the low light." |
| 12 | **Trail Notes** (XP) | Any Foraging XP | Each level: +1% Foraging XP. At 20: +20% | Folded map with a pencil on top, cream and moss | "Know where you have been, and the forest tells you where to go." |

---

## 4. Mining (primary Hardness)

Trained by stone, ore and the seasons. The pick gates (coal, iron, gold) do not change. Stats add to what a broken ore gives.

| # | Stat | Trained by | Effect (per level, value at 20) | Icon | Flavour |
| --- | --- | --- | --- | --- | --- |
| 1 | **Hardness** (primary) | Mining presses | Each level: pick breaks 1% faster. At 20: 20% faster | Ore boulder with a small pick, dusk-blue stone, gold vein | "Stone is only as hard as your patience." |
| 2 | **Vein Sight** | Breaking stone | Glint shows ore 2 blocks behind the stone at level 5, +1 block per 5 levels. At 20: 5 blocks | Stone with a single glint of light, dusk blue and cream | "Stone keeps its secrets from people who do not look." |
| 3 | **Flint Sense** | Breaking stone | Each level: +1% chance a stone break gives a Flint Chip. At 20: +20% | Flint flake, cream with a dusk-blue edge | "A sharp edge is a small thing, and a useful one." |
| 4 | **Glow Sense** | Breaking glow stone | Each level: +1% chance of Gem Dust from glow stone (base 1 in 3). At 20: +20% | Crystal shard glowing gold, plum core | "Lit from inside, always." |
| 5 | **Coal Keeper** | Breaking coal | Each 5 levels: +1 Coal Lump per break. At 20: +4 | Lump of coal with an ember glow, dark blue-purple, ember gold | "A little heat goes a long way down there." |
| 6 | **Iron Hand** | Breaking iron ore | Each level: +1% chance of a second Iron Ore. At 20: +20%. Stacks with the Double Ore perk | Iron ore chunk, rust and grey-blue, one flat face | "Iron likes a steady hand and an honest swing." |
| 7 | **Deep Cut** | Breaking ore below height 30 | Each level: +1% ore yield below height 30. At 20: +20% | Ore cross-section with a dark layer under it, plum band | "The deepest ore is the least shared." |
| 8 | **Dressed Stone** | Breaking stone | Each level: +1% chance a stone break gives a Chiselled Stone chip. At 20: +20% | Stone block with a chisel mark, cream and dusk blue | "Good walls start with good stone." |
| 9 | **Gold Eye** | Breaking gold ore | Each level: +1% chance of a second Gold Nugget. At 20: +20% | Gold nugget, bright gold, one white glint | "Gold looks at you when you look at it." |
| 10 | **Tailings** | Breaking stone | Each level: +1% chance a stone break gives Sand. At 20: +20% | Small heap of sand in a dish, cream and ochre | "Nothing down there is wasted, just moved." |
| 11 | **Frost Crack** | Breaking stone in Winter | Each level: Winter stone breaks 1% faster. At 20: +20% in Winter only | Stone with cracks of white frost, dusk blue | "Cold splits the rock for you, if you let it." |
| 12 | **Rock Notes** (XP) | Any Mining XP | Each level: +1% Mining XP. At 20: +20% | Chisel and hammer crossed, cream and dusk blue | "Notes on the stone are notes you keep." |

---

## 5. Combat (primary Ruby)

Trained by fights. Combat needs the enemy layer from `docs/plans/systems-mechanics.md` 4.4 to be real. Until then, the
combat stats show as locked, with the reason shown in the Skills page. That matches the Combat XP line in #325.

| # | Stat | Trained by | Effect (per level, value at 20) | Icon | Flavour |
| --- | --- | --- | --- | --- | --- |
| 1 | **Ruby** (primary) | Combat presses | Each level: +1% crit chance on a sword hit. At 20: +20% | Faceted ruby on a short cord, rust-red with a cream glint | "Red is a warning the stone gave first." |
| 2 | **Edge** | Sword hits | Each level: +1% sword damage. At 20: +20% | Short sword blade, cream steel, rust grip | "Keep it sharp, and it keeps you company." |
| 3 | **Thorn Guard** | Being hit | Each 4 levels: attacker takes 1 damage when it hits you. At 20: 5 damage | Round shield with thorns, moss and rust | "Some things are best left alone, and the rest learn it." |
| 4 | **Quick Swing** | Sword swings | Each level: swing time 0.01 s shorter. At 20: 0.2 s shorter, floor 0.4 s | Two curved arcs over a blade, cream on dusk blue | "Short swings are a kindness to the one who is not swinging." |
| 5 | **Mend** | Time without being hit | Each level: +0.1 HP per second regen. At 20: +2 HP per second | Heart-shaped leaf, moss green with a cream vein | "The body heals best when it is left alone a while." |
| 6 | **Second Wind** | Fights | Step at 5: first drop below 25% HP each fight heals 10 HP. Each 5 levels after: +5 HP more | Curled gust of wind, cream with a gold tail | "There is always one more breath, if you keep count." |
| 7 | **Quiet Step** | Walking near enemies without fighting | Each 4 levels: enemies notice you 1 block later. At 20: 5 blocks later | Footprint under a crescent moon, dusk blue and cream | "The best fight is the one that never starts." |
| 8 | **Thick Hide** | Being hit | Each level: 1% less damage taken. At 20: 20% less. Adds to Defense | Tanned hide patch with stitches, ochre and plum | "A hide that has been hit before takes it better." |
| 9 | **Set Stance** | Standing still before a swing | Each level: a swing after 1 s still adds 1% damage. At 20: +20% | Sword point down, boot planted on a stone, rust and cream | "Patience is also a weapon." |
| 10 | **Stagger** | Hitting enemies | Each 4 levels: enemy waits 0.1 s before its next attack. At 20: 0.5 s | Impact star on a stone, cream and gold | "A hard hit is a short pause, and pauses are useful." |
| 11 | **Tally** | Enemy kills | Each 5 levels: +1 Ruby per kill. At 20: +4 Ruby per kill | Notched tally stick, rust and cream notches | "Count them, then count what they cost." |
| 12 | **Battle Notes** (XP) | Any Combat XP | Each level: +1% Combat XP. At 20: +20%. Adds to the Combat XP line in #325 | Shield with a notched border, quill pen, cream and plum | "Write the fight down while your hands still shake." |

---

## 6. Fishing (primary Pearl)

Trained by casts, bites and catches (4.1 in `docs/plans/systems-mechanics.md`). Fishing Speed (the perk) is the base.

| # | Stat | Trained by | Effect (per level, value at 20) | Icon | Flavour |
| --- | --- | --- | --- | --- | --- |
| 1 | **Pearl** (primary) | Fishing presses | Each press: 2% chance per level of +1 Pearl. At 20: 40% | Pearl in an open shell, cream with a teal rim | "Shells keep what the water does not want back." |
| 2 | **Patient Line** | Bites landed | Each level: bite wait 2% shorter, on top of the perk. At 20: 40% shorter, floor 1 s | Bobber on a still pond, red and cream | "The fish come to the one who waits without moving." |
| 3 | **Hook Window** | Hooks set in time | Each level: hook window 0.02 s longer. At 20: +0.4 s | Ring with a clock hand, teal and cream | "The fish is quick, and so is your hand, with practice." |
| 4 | **Rare Scale** | Rare catches | Each level: Pike weight +0.5 of 100. At 20: +10 | Pike scale, teal and cream, a dusk-blue shine | "Big ones come up slowly, and so do you." |
| 5 | **Old Boot Luck** | Catching junk | Each level: Old Boot weight -0.1 of 100. At 20: -2 | Old boot with a small water drop, plum and rust | "The boot is a fish that gave up early." |
| 6 | **Long Cast** | Casts | Each level: cast reach +0.25 blocks. At 20: +5 blocks | Long arc of pale line, cream on teal | "A little further, and a little quieter." |
| 7 | **Run of Luck** | Catches of the same species in a row | Each level: +1% bite speed on the next bite after a catch of the same kind. Resets when the species changes. At 20: +20% | Three small fish in a line, teal and gold | "Where one swims, another follows." |
| 8 | **Ocean Calls** | Catches on the coast (water at sea level 47) | Each level: +1% catch chance on coast water. At 20: +20% | Two wave lines with a gull, teal and cream | "The sea always has one more." |
| 9 | **Winter Trade** | Catches in Winter | Each level: in Winter, catch weights move 1 point per level from Minnow to Trout. At 20: 20 points. Slower bites, better catch | Icicle on a fish tail, icy blue and cream | "Cold fish are slow, and they are worth the wait." |
| 10 | **Dawn Tide** | Casts at dawn or dusk (sky hour) | Each level: +1% bite speed at dawn and dusk. At 20: +20% | Low sun on the water, gold and plum | "The water is most willing when the light is low." |
| 11 | **Ripple Read** | Casts | Step at 10: a small ring shows 0.5 s before a bite. At 20: 1 s before the bite | Ring of ripple, cream lines on teal | "A warning from the water is a gift, if you read it." |
| 12 | **Fish Notes** (XP) | Any Fishing XP | Each level: +1% Fishing XP. At 20: +20% | Fishing hook on a page with a fish sketch, cream and teal | "Keep a note of the weather and the water, and the catch follows." |

---

## 7. General (primary Sapphire)

General is free to press (no cost). Its stats act across all skills and the Pack.

| # | Stat | Trained by | Effect (per level, value at 20) | Icon | Flavour |
| --- | --- | --- | --- | --- | --- |
| 1 | **Sapphire** (primary) | General presses | Each craft: 1% chance per level of a second copy. At 20: 20% | Blue sapphire on a stone plinth, dusk blue, cream plinth | "One stone, two of the same, if the hand is lucky." |
| 2 | **Stack Sense** | Any item stacking | Each 5 levels: +1 max stack for common materials. At 20: +4 | Stack of three flat bricks, cream and rust | "More in a pile than the pile had any right to." |
| 3 | **Lantern Oil** | Lanterns lit | Each level: lanterns burn 2% longer. At 20: 40% longer | Lantern with an oil drop, brass and cream | "The light is cheap, when you keep the oil full." |
| 4 | **Lighter Chain** | Any press | Each 4 levels: each Button press costs 1 less of the previous stat. Floor of 1, reached at level 16 | Short chain of three links, gold, cream background | "Every link that holds is one less to carry." |
| 5 | **Hearth Ledger** | Skill levels gained | Each level: +1% Hearth XP from every skill level. At 20: +20% | Open ledger with a small hearth flame, cream and rust | "Keep the tally and the hearth keeps you." |
| 6 | **Keeping** | Dropping items | Each level: ground drops last 2% longer. At 20: 40% longer | Small wooden box with a lid, rust and cream | "Put it down somewhere safe, and it stays safe a while." |
| 7 | **Waypoint** | Visiting a warp | Each 5 levels: warps cost 1 less Sapphire. Floor of 1. For the Warps tile when it exists | Stone waypoint with a lantern on top, dusk blue and gold | "Every road is a little shorter once you have walked it." |
| 8 | **Shelf** | Storing items | Each level: +1 storage slot on the Storage tile (later). At 20: +20 | Shelf with three jars, cream and ochre | "Put a place for things, and the things will find it." |
| 9 | **Thrift** | Crafts | Each level: 1% chance a craft gives back one ingredient. At 20: 20% | Coin purse with a small gold button, ochre and cream | "What was spent once can be spent again." |
| 10 | **Reach for Drops** | Picking up drops | Each level: pickup radius +0.1 block. At 20: +2 blocks | Hand with a faint curved reach line, cream and plum | "Things you want should come to you a little more." |
| 11 | **Errand** | Quest steps | Each level: +1% quest reward (items only). At 20: +20% | Folded note tied with string, rust and cream | "The job is smaller when someone else wrote it down." |
| 12 | **Ledger Notes** (XP) | Any General XP | Each level: +1% General XP. At 20: +20% | Open notebook with a quill, cream and dusk blue | "The first page of every good year is a list." |

---

## 8. Supersedes

### The six-action pipeline (`crates/orvale/src/gameplay/`)

- **`action.rs` (six Actions: Chop, Mine, Forage, Fish, Fight, Craft).** Retired as the input model. Each old action maps to the
  skill that owns its verb (D2 in `docs/plans/systems-mechanics.md`): Chop to Foraging, Mine to Mining, Forage to Farming, Fish
  to Fishing, Fight to Combat. Craft has no button and is free, like General. The enum stays in code until the migration
  lands, so no save breaks.
- **`stat.rs` (eight Families).** Retired. The Family names are dropped as a grouping. Each stat now sits in a skill, and the
  family's theme (Oak, Iron, Honey and so on) is kept only as flavour where a row fits.
- **`pipeline.rs` (action speed, Perfect chance, XP bonus).** The effects move onto the stat rows. Action speed becomes Swing
  Speed (Quick Swing) and Scythe Rhythm. Perfect chance becomes Ruby (crit) and Pearl (extra Pearl). The XP bonus becomes the
  twelve XP stats (Field Notes, Trail Notes, Rock Notes, Battle Notes, Fish Notes, Ledger Notes).
- **`reforge.rs` (prefixes).** The nine prefixes from #95 still exist, but each prefix boosts one skill's stat, not a family.
  Swift boosts Edge (Combat) on swords and Bark Lore (Foraging) on axes. An item still has one prefix slot.

### PR #95 (`docs/game/STAT_GEAR_LOOP.md`, draft)

- **The 50 stats in 8 families** are replaced by 72 stats in 6 skills. Each stat in this file is better than the old one:
  it has a trigger, a condition or a trade-off, an icon and flavour.
- **The overlaps flagged in #95** are settled here. Sap and Heartwood: Sap Tap (Foraging) only, no Heartwood stat. Strata and Depth: Deep Cut (Mining). Annual and Schooling: Seasonal Gather (Foraging) and Run of Luck (Fishing). Fire and Mold: Fire dropped, Twin Craft is Sapphire. Warmth and Padding: Thick Hide (Combat) only, Warmth cut.
- **Kept from #95:** the gear layers (tools per skill, three armour pieces, two accessories), reforges and Lock, the prefix list, the
  Gem Dust cost, and the rule that gear multiplies stats rather than replacing them.
- **Not in this file, and still open:** Chill, the bosses, the village buildings (Smithy, Kiln, Tavern, Well, Barn), seasonal
  Heirloom Seeds and the tier rings. These need their own plan once the stats are built.

### `docs/plans/systems-mechanics.md`

- Decision D1 is answered: the button line is the live model (this file). D2 is answered by the mapping in section 8.
- The stat parts of 3.9 (stat and gear loop) follow this file. Its gear rows still hold.

---

## 9. Build order (stats)

1. Add the stat catalogue: 72 entries in `catalog.rs` with ids `orvale:<key>`. Test: no clash, every row has a name, a source, an icon and a flavour line.
2. Stat levels and XP in `gameplay/profile.rs`. Save: one `stat` line per stat in `player.sav` (3.8 of `systems-mechanics.md`). Test: round trip, old saves load with zero.
3. Primaries first: they already exist in the button line. Wire Grain, Knot, Hardness, Ruby, Pearl and Sapphire effects.
4. Farming and Foraging rows next (they use the crop and tree rules that are already planned).
5. Mining, Fishing, General.
6. Combat last: it waits for the enemy layer (4.4).
7. Skills page shows each stat's level, effect, icon and flavour (menus-ui owns the page).

## 10. Acceptance (for every row)

- The icon is 16 by 16 pixels, in the palette in section 1, with shade in blue-purple and no black.
- The flavour line is one sentence and does not reference a mechanic that is not in the game yet.
- The effect and its numbers match the row. A test reads the row's table and checks the formula on a fixed level.
- A stat with a condition (season, time, tier, kill count) has a test for the condition and one for its absence.
- Numbers are placeholders until the balance pass. Each stat's numbers go into its decision file when it lands.

## 11. Weak spots, said plainly

- **72 stats is a lot to balance.** Expect to cut or merge some in the first playtest. The rows that are most likely to be cut: Shelf (depends on a page not built), Waypoint (depends on Warps), and Set Stance (may feel like a delay).
- **Two rows overlap the perks from #325.** Iron Hand and Log Splitter stack with Double Ore and Double Log. That is on purpose, but the stacking total needs a cap test.
- **Lighter Chain changes the button economy.** It lowers the cost of every press. Playtest it before it ships.
- **All 12 Combat stats are locked** until the enemy layer exists (4.4 in `systems-mechanics.md`). Nothing in that skill can train yet.
- **Icons and flavour are drafts.** The art has to be drawn or generated from the descriptions. Nothing here has been drawn.

## 12. Not in this plan

- Tool durability, pets, talismans, prestige and warps (their tiles exist; this file only mentions Waypoint and Shelf).
- Skill caps above level 20, prestige and any second-tier buttons beyond what #325 already sets.

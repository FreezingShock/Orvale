# Enchanting

Status: built in `crates/orvale_core/src/gameplay/enchant.rs` (12 Dec 2026). Numbers are placeholders for the balance
pass. Decision: `memory/decisions/2026-12-12-enchanting.md`.

Enchants are named, levelled bonuses written onto gear at the enchanting table and merged at the anvil. They borrow
the shape of Minecraft's enchanting (levels, exclusive families, anvil merging, Feather Falling) and Hypixel SkyBlock's
(pick the enchant you want, ultimate enchants, stat-based bonuses, tooltip list), with Orvale's own names and three
ideas of its own: **Pact** enchants, **surge** rolls and **Chorus**.

## How it works

- **Pick, don't gamble.** The table lists every enchant that fits the item (`table_rows`). You choose the enchant and
  the level. No random offers, so nothing is wasted on rerolls.
- **The skill opens levels.** Level I of an enchant opens at its `unlock` Enchanting level. Each level above needs 4
  more (Gilded: 3 more). Keenedge V needs Enchanting 17; Kingsbane V needs 47. Every level of every enchant opens by
  Enchanting 50 (a test checks it). The Enchanting skill page shows what opens at each level.
- **Surge.** Every Enchanting level is +1% surge chance (the skill's "+1% surge chance" bonus). On a surge the enchant
  lands one level higher than you paid for, never past the table cap.
- **Cost.** Lapis Lazuli for every level (3 per level, 6 for Gilded), Gem Dust from level IV (1 at IV, 2 at V),
  Diamonds for Gilded (1 per level), Redspark Dust for Pacts (2 per level). Every cost material drops in play (a test
  checks it). A refused enchant takes nothing.
- **XP.** Each enchant gives Enchanting XP: base x level x (1 + level / 4), so high levels pay more than their count.
  Enchanting Wisdom adds 1% per point. The skill uses the button skills' curve, starts at Lv 1 and shows up to 50 on
  the Hearthbook. Saved as `enchanting <xp>`.
- **Upgrade only.** Writing a level at or below the one on the piece is refused.

### Kinds

| Kind | Rule | Tooltip colour |
| --- | --- | --- |
| Normal | Stack freely. The anvil can push one level past the table cap (the **peak**). | Blue |
| Pact | One per piece. A big bonus with a stat that goes down. Opens at Enchanting 20. | Red |
| Gilded | One per piece. Opens at Enchanting 35 (the skill's "Gilded enchants" milestone). Listed first. | Light purple |

Enchants in the same group replace each other: Bulwark and Sanctum are both "guard". A new Pact or Gilded replaces
the piece's old one. `Applied::replaced` lists what went, so the table can say so.

### The anvil

`combine(target, sacrifice)` merges two copies of the same item, Minecraft style. Two equal levels make one more, up
to the peak; a higher level replaces a lower one; an enchant that clashes with one the target keeps is skipped.
`combine_cost` is 2 Lapis per level raised plus a Diamond per level that reaches a peak. Two enchanted books merge by
the same rules (`book::apply` on a book and a book).

## Enchanted books

Built in `crates/orvale_core/src/gameplay/book.rs` (12 Dec 2026). A book is a `Gear` of `orvale:enchanted_book`
(`Layer::Book`, never worn, gives no stats while carried) whose `enchants` list holds what it carries. Saves need no
change: it is a gear line with an enchant word.

- **Bind (table).** Pick any enchant and level the Enchanting skill opens, pay the table's cost plus 2 Wool (the
  pages), and a book lands in the bag. No piece of gear is needed, so you can enchant gear you do not own yet. The surge
  roll and the XP work as for gear (`book::bind`). Fit is not checked here; the book is checked where it lands.
- **Apply (anvil).** A book and a piece: every enchant on the book that fits the piece and does not clash with one it
  keeps is written on, by the anvil's merge rules (`enchant::book_preview`). An unfit enchant is skipped, and a book
  with nothing the piece takes is refused (`DoesNotFit`). Cost is `combine_cost`; the book is used up
  (`book::apply`, `book::preview` for the screen).
- **Look.** `book_forge.rs`: a thick book in fine voxels with a gold spine and corner caps. The cover takes the shimmer
  colour of its kind (blue Normal, light purple Gilded, red Pact) and the gem and runes glow, so the icon's halo is
  its glint. A book with no enchant is plain brown. Rarity is the best enchant's level colour (`level_rarity`).
- **Tooltip.** The enchant chips, "Goes on: Swords", "Use it on a piece at an anvil."
- **Wired through:** `/give`, `/enchant` on a held book (writes any level), saves.

## The enchant burst

`enchant_fx.rs`, recipes on the one particle system (`terrane_core::particles`): a ring of motes that climbs round the
player, a star of sparks from the chest and a rising column, tinted in the shimmer colour. A surge adds a second, wider
ring and a white flash. At most 168 particles (a surge), under a quarter of the pool. The Hud asks for it with
`hud.enchant_bursts.push((rgb, surged))`; the app throws it round the player each frame. The sound is
`Event::EnchantApply` (`hud.cues`).
Captures: `enchant_burst_<normal|gilded|pact|surge>_<pct>`, `hud_icons_books`, `hud_tip_enchant_book`.

## Damage reduction

Two new stats cut damage, both live in play now (`health.rs`):

- **Ward** (Sanctum, 1% per level per piece): a share off every hit, after Defense. Cap 60%. Stands in for SkyBlock's
  True Defense. A full set at Sanctum V is 20%.
- **Fall Guard** (Cushion, boots, 12% per level): a share off fall damage before Defense. Cap 80%. Minecraft's Feather
  Falling as a stat. Cushion IV is 48%, the anvil's Cushion V 60%.

Falls are the only damage today. Every new damage source must go through `health::warded`.

## The enchants

Per level. "Tools" is every press and break tool that is not a sword. Live in play now: Health, Defense, Regeneration,
Reach, Ward and Fall Guard. The rest show on the tooltip and the profile like every other gear stat until their
systems read them.

| Enchant | Goes on | Table cap | Kind | Per level | Opens at | Group |
| --- | --- | --- | --- | --- | --- | --- |
| Keenedge | Sword | V | Normal | +4 Strength | 1 | |
| Bloodletter | Sword | V | Normal | +8 Crit Damage | 3 | |
| Truesight | Sword | V | Normal | +2% Crit Chance | 6 | |
| Flurry | Sword, Gloves | IV | Normal | +3 Attack Speed | 8 | |
| Siphon | Sword | III | Normal | +0.5 Regeneration | 12 | |
| Bloodpact | Sword | III | Pact | +12 Strength, -15 Health | 20 | |
| Kingsbane | Sword | V | Gilded | +3 Strength, +6 Crit Damage | 35 | |
| Bulwark | Armour | V | Normal | +3 Defense | 1 | guard |
| Sanctum | Armour | V | Normal | +1% Ward | 10 | guard |
| Vigor | Armour | V | Normal | +4 Health | 2 | |
| Rekindle | Armour | V | Normal | +0.2 Regeneration | 14 | |
| Lorekeeper | Helmet | V | Normal | +6 Intelligence | 5 | |
| Deepbreath | Helmet | III | Normal | +15 Respiration | 4 | |
| Heartwood | Chestplate | III | Normal | +10 Health | 16 | |
| Stride | Leggings | V | Normal | +3 Speed | 6 | |
| Cushion | Boots | IV | Normal | +12% Fall Guard | 3 | |
| Stonebound | Armour | III | Pact | +8 Defense, -4 Speed | 20 | |
| Chorus | Armour | V | Gilded | +0.1 Health for every enchant level on your worn armour | 35 | |
| Swiftdelve | Pickaxe, Shovel | V | Normal | +12 Mining Speed | 1 | |
| Prospector | Pickaxe | III | Normal | +15 Mining Fortune | 8 | |
| Timbercut | Axe | V | Normal | +0.05 Sweep per level | 1 | |
| Grovekeeper | Axe | III | Normal | +15 Foraging Fortune | 8 | |
| Bountiful | Hoe | V | Normal | +12 Farming Fortune | 1 | |
| Finesse | Tools | V | Normal | +1% Perfect Chance | 5 | |
| Insight | Tools | IV | Normal | +3 Wisdom of the tool's own skill | 10 | |
| Longarm | Tools, Sword | II | Normal | +0.25 Reach | 15 | |
| Lodestar | Tools | V | Gilded | +4 Magic Find, +2% Perfect Yield | 35 | |
| Goldthread | Trinkets | III | Normal | +2 Magic Find | 6 | |

Talismans are never enchanted. A fishing-rod enchant (Tidecall, Fishing Speed) waits for a rod item.

## Where it shows

- **Tooltip** (Nate's reference, 12 Dec): under the stat rows, a rule with a diamond, then a centred block of chips
  (`enchant::chips`, drawn by `orvale_game/src/hud_tip_enchants.rs`): each name in caps in its kind's colour, then a
  level badge filled with the rarity colour of how far the level is toward its peak (`level_rarity`: past the table cap
  Mythic, at the cap Legendary, then Epic from 75% of the peak, Rare from 50%, Uncommon from 25%, else Common). Gilded
  first, then Pact, then the rest. Four or more enchants widen the plate so about three fit a row. Hold Shift to list
  each enchant's effect under the block, with attribute icons (`hud_tip_rich`). Each stat row's breakdown has an
  enchant part in blue. Captures: `hud_tip_enchant`, `hud_tip_enchant_helmet` (add `TERRANE_TIP_EXPAND=1` for the
  Shift view).
- **Numerals:** Settings, Interface, "Roman numeral enchant levels" (`roman_numerals`, on by default). Off writes 5
  instead of V in tooltips and breakdown labels.
- **Profile:** the attribute breakdown has an "Enchants" line (`stats::Source::Enchant`), Chorus included.
- **Skills page:** Enchanting has an XP bar, "Trained by The enchanting table", and each level slot says what opens.
- **Shimmer:** `enchant::glint(&Gear)` gives the colour for any glint or particle burst: light purple with a Gilded
  enchant, red with a Pact, blue otherwise. Bursts go through the shared particle system (`terrane_core::particles`)
  once it is on `main`.

## The /enchant cheat

`/enchant <enchant> [level]` (Allow cheats) puts any enchant at any level from 0 to 255 on the held gear, past the peak
and off its fit, with no cost and no clash rules (`enchant::force`). No level means the in-game max; 0 takes it off;
`/enchant clear` takes all off. The suggestions show each enchant's fit and max ("max V, anvil VI"). Level badges draw
their numeral in Jersey 10, the tooltip number font (`look::number_font`).

## Hooks for the table and anvil modals

The table and anvil modals (their own thread) call these and nothing else:

| Call | Use |
| --- | --- |
| `table_rows(&gear, profile.enchanting.level())` | The list: each row's enchant, current level, offered level and lock reason |
| `cost(def, level)`, `can_apply(...)` | Price and grey-out reason for a level button |
| `apply(&mut gear, &mut profile.inventory, &mut profile.enchanting, wisdom, key, level, rng.below(100))` | Write it; returns `Applied { level, surged, xp, level_up, replaced }` |
| `combine_preview`, `combine`, `combine_cost` | The anvil's preview, merge and price |
| `glint(&gear)` | The colour for the apply burst |
| `book::bind`, `book::can_bind`, `book::bind_cost` | The table's "bind to a book" button |
| `book::preview`, `book::apply` | The anvil's book preview and apply |

`wisdom` is `stats::totals(&profile).get(Stat::WisdomEnchanting)`.

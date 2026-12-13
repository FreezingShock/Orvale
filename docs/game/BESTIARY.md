# Bestiary and Magic Find

Status: built 13 Dec 2026 (thread "Build the Hearthbook bestiary"), from Nathan's answers to nine questions the same
day. Checked with unit tests, headless captures and `bestiary_kills.input` (Linux, lavapipe). Not yet seen on a GPU.

## Where it is

The **Bestiary** tile sits right of the Workbench on the Hearthbook's second row (rows 7 / 3 / 3), with its own paw
glyph (E0A6). It follows the Collections rules: no breadcrumb, Back and Close, yellow "Click to view!", milestone
colours (green reached, yellow next, red locked), badges in the pixel font, bars from `tip_progress`.

- **Home:** one slot per family, then **Milestones**. Chips: creatures met, milestone.
- **Family pages:** Undead (glyph E081, dark green) holds Zombie and Skeleton; Wild (E071, gold) holds Sheep, Hare,
  Deer and Fox. A family with no creatures stays hidden. Unmet creatures are greyed and locked but still open their
  tier list.
- **Creature pages:** the ten tiers as two rows of five. Each tier's tooltip lists its rewards and the kills bar.
  A tier opens its reward page (`rewards::Of::Tier`), with a pager across the ten.
- **Milestones page:** twelve milestones, two rows of six, each with its own reward page.

Each creature has its own glyph (E0A0 to E0A5) in a chat colour that matches its mood: Zombie green, Skeleton grey,
Sheep white, Hare yellow, Deer gold, Fox red.

## Rules (`orvale_core::gameplay::bestiary`)

- **Tiers I to X** at 5, 15, 30, 60, 100, 175, 275, 400, 600 and 1000 kills, one ladder for every creature.
- **Each tier, against that creature only:** +1 Magic Find, +1 Strength (scales player damage to it), +5% Combat XP from
  it. **+5 Hearth XP** per tier.
- **Milestones:** one per 5 tiers in total (12 in all): **+2 Health** and **+10 Hearth XP** each.
- **Kills count in every game mode,** creative too. Deaths to each hostile are tracked.
- A new tier opens the **unlock card** ("Bestiary tier up"); the Hearthbook key on it opens that creature's page.
- Save line: `bestiary <creature> <kills> <deaths>`.

## Magic Find

Magic Find is the second-copy roll and nothing else: it does not raise rare-drop chances.

- It applies only to a creature at **Tier I or higher**. The value is the player's Magic Find plus that creature's
  Bestiary Magic Find.
- Each dropped item rolls once: `chance = base x (1 + MF / 100)`, capped at 100%. The base is **10%**, or the drop's own
  chance when that is rarer (a 2% Ember has a 2% base). A win drops the same count again
  (`creatures::drops::lucky`).
- A win shows a **LUCKY FIND!** toast (pink, `notice::Kind::LuckyFind`), not a chat line.
- Fishing pearl luck moved off Magic Find onto the new **Treasure Chance** stat (Fishing group, glyph E025, gold).
  The fishing modifiers that gave Magic Find (Driftline, Stillwater, Leviathan) now give Treasure Chance.

## Hostile drops (`creatures::drops`)

| Creature | Drops |
|---|---|
| Zombie | 0-2 Rotting Flesh; Tattered Cloth 40%; Ember 2% from Lv. 10 |
| Skeleton | 1-2 Bone; 0-2 Arrows; Ember 2% from Lv. 10 |

Rotting Flesh, Tattered Cloth and Bone are new Combat collection items with code-drawn models (`item_look.rs`).
Item keys: `orvale:rotting_flesh`, `orvale:tattered_cloth`, `orvale:bone`.

## Code

- Rules and store: `orvale_core/src/gameplay/bestiary.rs`; `Profile::bestiary`; stats `Source::Bestiary`.
- Pages: `orvale_core/src/hub/bestiary.rs`; drawn in `orvale_game/src/menu/book.rs` (`BookPage::Family`, `Mob`,
  `BeastMilestones`) and `book/rewards.rs`.
- Unlock card: `orvale_core::tier_card::Unlock::for_beast`, drawn in `orvale_game/src/tier_card.rs`; the engine calls
  the `Game::creature_tier_up` hook.
- Kill, death, Strength, XP and Magic Find hooks: `terrane_app/src/app/frame.rs` (`on_struck`, `beast_strength`,
  `hostile_hit`).
- Script check: `expect kills <creature> <n>`.

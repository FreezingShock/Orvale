# The button line

The base of the button simulator: six skill buttons in a line on a paved pad just east of the spawn plaza.
Code: `crates/orvale_core/src/buttons/` (rules, layout, looks, save). Window glue: `terrane_app/src/app/character.rs`
(the `ButtonLine` section), with one call each in `frame.rs`, `input.rs`, `chat_keys.rs` and `mod.rs`.

## The six buttons

Each button is one shrine: a 3 x 3 dais you stand on, two posts and a lintel in the skill's material, an arm
over the dais with a glowing sigil, and the skill's model floating under it, just above a standing player's
head. A rim light along the dais front fills with progress to the next skill level. Nothing in a shrine is a
solid block. Left to right as you stand on the daises (west to east):

| Button | Gives | Spends | Skill XP | Frame | Model |
| --- | --- | --- | --- | --- | --- |
| General | +1 Sapphire | nothing | 1 | Marble | Small cairn with a sapphire and a lamp |
| Farming | +1 Grain | 5 Sapphire | 2 | Thatch | Bound wheat sheaf on a hay base |
| Foraging | +1 Knot | 5 Grain | 3 | Trunk | Autumn sapling in a stump |
| Mining | +1 Hardness | 5 Knot | 4 | Dark stone | Ore boulder with a pickaxe |
| Combat | +1 Ruby | 5 Hardness | 5 | Tile | Sword in a stone, shield |
| Fishing | +1 Pearl | 5 Ruby | 6 | Birch | Leaping fish over a pool, pearl shell |

Each button spends the stat of the button before it. Each point of the stat one step up the line boosts this button's gain: Grain adds 100% per point to Sapphire, Knot 125% to Grain, Hardness 150% to Knot, Ruby 175% to Hardness, Pearl 200% to Ruby. Fishing has no boost. The tooltip's Boost row shows it. A press you cannot pay for is refused, changes nothing, and
shows "Need 5 Grain (have 2)". Numbers are placeholders in `buttons::BASE`. Skill level n needs
25 * n * (n + 1) / 2 XP, up to level 100. The Hearthbook Skills page shows the six button skills, and each
skill level adds 10 Hearth XP.

## Stats and attributes

Stats (Sapphire, Grain, Knot, Hardness, Ruby, Pearl) are what buttons trade. Attributes (Health, Speed, Strength,
Defense, Luck, Reach) are the body's numbers, listed in `buttons::Attribute`. Buttons never change attributes;
gear and level will.

## Pressing

- Right-click a button (anywhere on its shrine, within 5 blocks), or hold right-click on it.
- Step on its plate, or stand on it.
- Every input goes through one `Presser`: at most one press per 0.25 s of game time, shared by all six buttons.
  Mixing inputs, clicking two buttons, spam-clicking, high or low frame rates and long stalls all give at most
  4 presses a second. A stall gives one press, never a catch-up burst. Each case has a test in `buttons/mod.rs`.
- No presses while a menu, the chat or the Pack is open, in Spectator, or in capture mode.
- There is no separate "use" key yet; right-click is the use button.

## Feedback

The dais sinks (and stays down while you stand on it, its rim pulsing at the press rate), the model squashes and
springs back, the rim and the glowing parts flash in the skill colour, ten glowing motes burst out, and a "+1 Grain  −5 Sapphire" line floats up and fades.
Models sway gently and turn to face a player within 6 blocks. A refused press shakes the model and dims the rim
to the shade colour.

## Tooltip and stats sidebar

Aim at a shrine for 0.15 s and a tooltip (style 2: chamfered plate, lined border, gold accents) shows right of the
crosshair: gain and cost, how many presses you can pay for (or how many more you need), the skill's level and XP
bar, and its attributes ("soon" for ones not live yet). Data: `buttons::sidebar::tip`.

The stats sidebar (glass, 300 px, left edge) slides in when you step onto the pad and out 1.5 s after you leave.
K pins it open anywhere. It shows the stat chain with floating +/- ghosts, the next press of the shrine you stand
on or aim at, skills with XP bars and tier badges (I lit, locked ones show their opening level), skill attributes,
and this visit's presses with a 30 s presses-per-second graph. Attributes and the visit section drop out on short
screens. The sidebar's top sits 12 px under whatever the HUD puts in the top left: the F3 panel writes its bottom
edge to egui temp data `hud.top_left_bottom` (`character::TOP_LEFT_BOTTOM`) each frame; with nothing written it
starts 16 px from the top. Hidden while a menu, the chat or the Pack is open.

## Saving

In the world's player save (`saves/seed_<n>/player.sav`) as `button` lines, written with the rest of the player
(every 30 s, on Back to Title, on quit and before a seed change). See `docs/game/SAVES.md`. A ledger from the old
per-seed file (`<config>/buttons/<seed>.txt`, used only by #285) is read once when the save has no button lines.

## Tiers and level tracks

`buttons::TIERS` is the tier table, from `docs/plans/skill-stats.md` section 1c. Tier n gains n primaries per press
and costs 5 n, and opens at skill level 0, 3, 8 and 14 (the gates are placeholders for a playtest). `buttons::button(skill, tier)`
builds a tier's button and `Ledger::tier_open` checks it.

`buttons::tracks` reads the same table and adds the grouped stat-row schedule: a skill opens 4 rows at level 1, 6 at 2,
7 at 3, 9 at 5, 11 at 8 and all 12 at 12. Level 0 opens no rows (the tier-1 button still works). Combat's rows stay locked
until the enemy layer exists (`tracks::ENEMIES_BUILT`). `tracks::next_unlock` gives the next level that opens something,
for "locked until level N" labels. Unlocks never close.

Only tier 1 stands in the world. Tier 2 and up need a layout and models before they can be pressed.

## Sound

Each press plays `Sound::Press(i)`: a soft stone thunk under a chime, pitched up the line (A4 pentatonic). A
refused press plays a dull knock (`Sound::Refused`). Both go through the voice limiter.

## What skills do in play (`buttons::perks`)

Each skill level adds a little of one attribute (placeholder numbers):

| Skill | Attribute | Per level | Effect |
| --- | --- | --- | --- |
| Mining | (folded into Mining Fortune, 7 Dec) | +4% per level as Mining Fortune | stone, cobble, sand, gravel, ores drop extra (`gameplay/pipeline.rs` `mining_mods`) |
| Farming | Double Crop Chance | +4% | plants and crops drop extra |
| Foraging | Foraging Speed | +4% | wood breaks faster |
| Foraging | Double Log Chance | +2% | wood drops extra logs |
| Fishing | Fishing Speed | +3% | shown only; fishing is not built |
| Combat | XP Increase | +2% | shown only; enemies are not built |

Over 100% gives a sure extra plus a chance at one more. Rolls hash the cell and a running break count, so they
replay the same way and average out to the chance exactly (tested over 20,000 breaks). The attributes show on the
Hearthbook Profile page and in each skill's tooltip on the Skills page.

## Not done yet

- Level tracks are data only (`buttons::tracks`). Nothing shows the rows on the Skills page yet.
- Tier 2+ buttons in the world.
- The stats do nothing in play yet (the existing gameplay `Profile` stats are separate).

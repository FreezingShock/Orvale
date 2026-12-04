# The button line

The base of the button simulator: six skill buttons in a line on a paved pad just east of the spawn plaza.
Code: `crates/orvale/src/buttons/` (rules, layout, looks, save). Window glue: `terrane_app/src/app/character.rs`
(the `ButtonLine` section), with one call each in `frame.rs`, `input.rs`, `chat_keys.rs` and `mod.rs`.

## The six buttons

Left to right as you stand on the plates (west to east):

| Button | Gives | Spends | Skill XP | Plinth | Model |
| --- | --- | --- | --- | --- | --- |
| General | +1 Sapphire | nothing | 1 | Marble | Small cairn with a sapphire and a lamp |
| Farming | +1 Grain | 5 Sapphire | 2 | Thatch | Bound wheat sheaf on a hay base |
| Foraging | +1 Knot | 5 Grain | 3 | Trunk | Autumn sapling in a stump |
| Mining | +1 Hardness | 5 Knot | 4 | Dark stone | Ore boulder with a pickaxe |
| Combat | +1 Ruby | 5 Hardness | 5 | Tile | Sword in a stone, shield |
| Fishing | +1 Pearl | 5 Ruby | 6 | Birch | Leaping fish over a pool, pearl shell |

Each button spends the stat of the button before it. A press you cannot pay for is refused, changes nothing, and
shows "Need 5 Grain (have 2)". Numbers are placeholders in `buttons::BASE`. Skill level n needs
25 * n * (n + 1) / 2 XP.

## Stats and attributes

Stats (Sapphire, Grain, Knot, Hardness, Ruby, Pearl) are what buttons trade. Attributes (Health, Speed, Strength,
Defense, Luck, Reach) are the body's numbers, listed in `buttons::Attribute`. Buttons never change attributes;
gear and level will.

## Pressing

- Right-click a button (plate, plinth or model, within 5 blocks), or hold right-click on it.
- Step on its plate, or stand on it.
- Every input goes through one `Presser`: at most one press per 0.25 s of game time, shared by all six buttons.
  Mixing inputs, clicking two buttons, spam-clicking, high or low frame rates and long stalls all give at most
  4 presses a second. A stall gives one press, never a catch-up burst. Each case has a test in `buttons/mod.rs`.
- No presses while a menu, the chat or the Pack is open, in Spectator, or in capture mode.
- There is no separate "use" key yet; right-click is the use button.

## Feedback

The plate sinks (and stays down while you stand on it), the model squashes and springs back, its glowing parts
flash in the skill colour, ten glowing motes burst out, and a "+1 Grain  −5 Sapphire" line floats up and fades.
Within 18 blocks of the pad a Stats panel (style 2: sharp plate, lined border, gold accents) shows each stat and
skill level on the right of the screen.

## Saving

In the world's player save (`saves/seed_<n>/player.sav`) as `button` lines, written with the rest of the player
(every 30 s, on Back to Title, on quit and before a seed change). See `docs/game/SAVES.md`. A ledger from the old
per-seed file (`<config>/buttons/<seed>.txt`, used only by #285) is read once when the save has no button lines.

## Not done yet

- Hearthbook Skills page and Hearth Level do not read button XP yet.
- No upgrades or second-tier buttons.
- No press sound.
- The stats do nothing in play yet (the existing gameplay `Profile` stats are separate).

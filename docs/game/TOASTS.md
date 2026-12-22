# Toasts: the popup notices at the top of the screen

A toast is a card at the top of the screen: an announcement, a level-up, a meal, a warning, a game mode change.
It has a glyph in its own well, a small label and a title. It can also carry a few wrapped lines and stat chips,
and grows to fit them.

Code: `crates/terrane_core/src/toast.rs` (the rules, no graphics), `crates/orvale_core/src/notice.rs` (the kinds,
their colours and glyphs, line wrapping), `crates/terrane_app/src/app/notify.rs` (the calls and presets),
`crates/terrane_app/src/toast.rs` (drawing).

## Calling it

```rust
use orvale_core::notice::Kind;

self.notify(Kind::LevelUp, "XP Level 4", None);
// With a detail: it shows under the title (up to 4 lines) and goes to the chat in full.
self.notify(Kind::Warning, "World not saved", Some("Saving this world failed (disk full)."));
```

`notify_styled` takes a glyph and colour of your own (a game mode's, a Hold's). `push_toast` also takes stat
chips and writes no chat line (meals and quick equip write their own). Keep using these: the card sizes itself.

## Kinds

| Kind | Label | Colour | Glyph |
| --- | --- | --- | --- |
| `Announcement` | ANNOUNCEMENT | Yellow | E049 flag |
| `LevelUp` | LEVEL UP | Green | E062 up arrow |
| `Milestone` | MILESTONE | Gold | E01A star |
| `ModeChange` | GAME MODE | the mode's | the mode's |
| `LuckyFind` | LUCKY FIND! | Light purple | E01C sparkle |
| `Equipped` | EQUIPPED | Aqua | E042 talisman |
| `EquipRefused` | CAN'T EQUIP | Red | 2716 cross |
| `Thinway` | THINWAY | nearest to the Hold's | E067 pin |
| `Food` | WELL FED | Dark green | E04F apple |
| `Fishing` | FISHING | Dark aqua | E052 rod |
| `CantDo` | NOT YET | Red | 2716 cross |
| `Warning` | WARNING | Red | E03E exclamation |
| `Saved` | SAVED | Green | 2714 check |
| `Defeat` | KNOCKED OUT | Red | E081 skull |

Colours are only the 16 chat colours. The plate is the tooltip plate the menus use.

## The rules

- At most **3** toasts show at once, **6** alive. A fourth pushes the oldest out fast. On a short window the
  oldest ones that do not fit in the top two thirds are not drawn.
- A toast holds 3.0 s, plus 1.1 s a line of detail and 0.8 s for chips, at most 8 s.
- The same card asked for again while it shows does not enter twice: it counts (`x2`), hops and holds afresh.
- While a menu, the Pack or an unlock card covers the screen the stack **waits**, so nothing is missed.
- Entrance (0.38 s): drops in as a narrow plate, springs open, the glyph pops, the words slide in, a white
  flash and one light sweep. Exit (0.34 s): the inside fades, the plate draws in and lifts.
- A line along the bottom drains as the time runs out.

The core tests in `terrane_core::toast` check these.

## Sharing the top middle (21 Dec)

One thing at a time under the season pill. The collection and level-up card comes first (popups wait for it), then
popups, then the biome card. The biome card waits for both (and for a menu), folds away in 0.2 s if either arrives,
comes back if it had not been read, and is dropped if the player has moved to another biome (`biome_entry::Turn`).
The block panel slides under the popups, and is left out when that would push it down to the crosshair.
Capture `top_middle` puts a Hearth Level card and a biome card up together: only the level card should show.

## Drawing and cost

Toasts are drawn in the chat's egui pass (`chat_frame`): two `ui.run` calls in one frame send font uploads to the
wrong pass and panic. Bench: `cargo test --release -p terrane_app toast_draw_cost -- --ignored --nocapture`.

## Captures

`toast_stack`, `toast_burst`, `mode_toast`, `toast_cards` (chips, wrapped warning, repeat), `toast_more`,
`toast_motion` (mid-entrance).

## The collection unlock card

A claimed collection tier shows its own card, not a stack toast (Nate, 10 Dec 2026: "C for the collection level up").
It is a plate at the top middle, under the season pill. Rules and timings: `crates/orvale_core/src/tier_card.rs`
(`Unlock::for_tier`, `Queue`, `timeline`, `spark`, `ember`; no graphics). Drawing: `crates/orvale_game/src/tier_card.rs`,
called from `chat_frame` through `Game::tier_card_ui`. The break handler calls `app::notify::tier_up_effects` for every
tier `Collections::record` returns, which unlocks the tier's recipes and calls `Game::tier_up`.

- Layout (redesigned 15 Dec, Nate's picks from mockups): everything on one centre line, gold accent for every
  collection card (a Bestiary card keeps its family colour). Label, item slot, name (Marcellus), "Milestone III of V"
  (serif words, Jersey 10 numeral), pips, then the shared gold diamond divider (`hud_tip_bar::divider`).
- Rows: the attribute's own glyph (`stats::ICONS`), serif name, dotted leader, then `+previous`, a bobbing green arrow (E062)
  and `+now` in Jersey 10. The values are the item's running total of that stat before and after this milestone
  (`Buff::before`, `Buff::amount`). Hearth XP is the last row: dark gray "+", aqua amount. A second divider, then each
  recipe centred: slot, serif name in its rarity colour, gray "RECIPE". Serif for words, pixel font for values only.
- Motion: a light line grows from the middle (0.30 s), the plate unfolds from it with a small overshoot and a spark
  burst, the item and name come in, the tier track fills to the new diamond (it flashes as it lights), then each row
  slides in 0.22 s after the last (`STAGGER`), with a flash in its colour. A thin line along the bottom edge drains
  while the card holds. Embers drift under the plate.
- Leaving (18 Dec): the entrance played backwards. The inside fades, the plate folds back to the light line, the line
  draws in (`EXIT` 0.55 s). **No click is needed.** A card holds `hold_for(rows)` = 4.2 s plus 0.7 s a row, at most 8 s.
  A newer card replaces the one showing: the old one folds away in `SWAP_EXIT` (0.30 s), then the new one opens. Only
  the newest waits, so a burst shows its last card. A left click is no longer taken by the card (it breaks blocks).
- Content: the item's slot, name and tier; the next milestone's count (or "Final milestone reached"); stat rows;
  recipes unlocked.
- Keys: the Hearthbook key (M by default) answers the card: it folds away and the book opens on Collections (an open
  book is only turned to them). That is a shortcut, not a requirement.
- Other mechanics: build any card with `Unlock::custom(label, name, glyph_code, tier, of)` (`of` 0 = no tier track), add
  rows with `.with_stat(Stat, now, Some(before))`, `.with_xp(n)`, `.with_text(name, glyph, colour, amount, percent)`,
  `.with_recipe(key)`, optionally `.with_accent(rgb)`, then `TierCard::show(unlock, now)` in `orvale_game`. Colours are
  one set in `pal` (`orvale_game/src/tier_card.rs`); rows take the attribute's own colour. Preset: `tier_card_custom`.
- Adding rewards: put `Reward::Recipe("<recipe key>")` or `stat(..)` in an item's ladder (`gameplay/collection.rs`). A
  test checks every recipe key is real. Iron Bars and Cobblestone grant the Forgeplate and Slate armour recipes from
  tier II. Those recipes also unlock by holding the material (`recipe::sync_unlocks`), so the tier does not gate
  them yet. Only the Mining ladders exist, so only they raise a card.
- Captures (`tier_card_fold` and `tier_card_custom` added 18 Dec): `tier_card_wind`, `tier_card_open`, `tier_card_rows`, `tier_card`, `tier_card_exit`, `tier_card_iron`, `tier_card_first` (milestone I: Health +0 up +5).
  Script: `docs/workflow/input-scripts/collection_unlock_card.input` (uses the new `collect` and `expect card` lines).

### Unified frame (19 Dec)

The card wears the tooltip's look so it matches the Hearthbook's Collections tooltip: `plate::tooltip_plate` plus
`stroke_bevel` in the item's rarity colour with the rarity's corner ornaments (`hud_tip_frame::ornaments`), a
`hud_tip_bar::heading_divider` header (`[ COLLECTION MILESTONE ]`), the name in the item's lightened rarity colour, and the
shared gold diamond divider. The halo, accent wash, double border and embers were removed. Cards of other mechanics use
their accent colour and no ornaments. Shots: `/mnt/project-files/collection-milestone/unified_*.png`.

### Compact layout, level-up cards (19 Dec)

- One row holds the item slot, its name and, on the right, the live count in the pixel font (a collection's lifetime
  count, read from the profile each frame, so it climbs while the card holds) with "collected" under it. A card with
  no count shows `Unlock::sub` there ("Level 12"). Under it: `Milestone III of V` left, `Next at N` right, the track.
- Everything that was gold wears the frame colour (the item's rarity): header text and rules, dividers, slot, track,
  count. Rows keep each attribute's own colour.
- Skill level-ups and Hearth Level-ups use the same card (`Unlock::for_skill`, `Unlock::for_hearth`, through
  `Game::skill_level_card` and `Game::profile_level_card`). The Hearth toast is gone; its chat line stays. The card's
  rows come from the skill's reward page and from `hearth::rewards_at` (stat totals before and after, title, emblem).
  New row kinds: `with_word` (name, word on the right) and `with_line` (text only).
- Opening: the plate fades in as it unfolds (no empty dark panel), and a replaced card hands over once its plate has
  folded to the light line, so the new line grows from the old one.
- Presets: `tier_card_skill`, `tier_card_hearth`; shots `/mnt/project-files/collection-milestone/v3_*.png`.

### Restyle to match the popups (21 Dec)

Same layout, words and wind-up. Added: frame, row and skill colours snapped to the 16 chat colours; a quiet glow and
edge studs (`plate::glow`, `plate::studs`, shared with the toasts); colour falling behind the header; each reward row
in a band with its glyph in a well, centred by its ink; `REWARDS` and `UNLOCKED` headings; on collection cards the
count each tier starts at and a thin fill towards the next one; the plate widens as it unfolds; one soft light sweep.
The spark burst went from 26 to 12.

### Runs of levels, and room for the chat (21 Dec, from the GPU check)

A level that follows the card just shown joins it (`Unlock::absorb`, within `JOIN` seconds) and the chat gets one
message (collection tiers too): "Level 19 to 25", stats from before the run to after it, a repeated line counted ("x7"). While a card is
up the chat lines stay left of it, and they never reach the boxes at the top left. Headings fade with their rows.
Preset: `tier_card_run`.


# Toasts: short notices in the plate style

A toast is a short notice at the top of the screen: an announcement, a level-up, a milestone, a game mode
change. It says one line. A longer breakdown goes to the chat, and the toast says "details in chat".

Code: `crates/terrane_core/src/toast.rs` (the rules, no graphics), `crates/orvale_core/src/notice.rs` (the kinds),
`crates/terrane_app/src/app/notify.rs` (the call and the presets), `crates/terrane_app/src/toast.rs` (drawing).
The look is the mode toast from #130, which is now drawn by this stack (see `PLATE_STYLE.md`).

## Calling it

```rust
use orvale_core::notice::Kind;

// A short line on screen. With a detail, the detail also goes to the chat as a system line.
self.notify(Kind::LevelUp, "Level 4 reached", Some("Level 4: you have 2 stat points to spend."));
self.notify(Kind::Announcement, "Night is coming to Orvale", None);
```

`App::notify(kind, text, detail)` is `pub(crate)` in `app/notify.rs`. A real mode change calls it (the G
switcher and `/gamemode`, in `switcher.rs`), so `ModeChange` is the first kind in use.

## Kinds

| Kind | Tag on the plate | Tone | Used for |
| --- | --- | --- | --- |
| `Announcement` | ANNOUNCEMENT | Plain (Ember tag and diamond) | Story beats, world news |
| `ModeChange` | GAME MODE | Plain | A game mode set or changed |
| `LevelUp` | LEVEL UP | Gain (Glow tag and diamond) | Level, stat points |
| `Milestone` | MILESTONE | Gain | A first build, a first season, and the like (`notice.rs`). No milestone calls it yet |

A new kind means a new row in `orvale_core::notice` and in this table. Engine code does not name kinds.

## The rules

These are in `terrane_core::toast`, with no graphics or game names:

- At most **3** toasts show at once (`MAX_VISIBLE`). A fourth pushes the oldest out.
- Up to **6** toasts can be alive at once, leaving ones included (`MAX_LIVE`). Past that, the ones already
  fading are dropped at once, oldest first.
- A toast enters in `ENTER` (0.22 s): it fades in and drops 10 points into its slot (ease-out).
- A toast holds for `HOLD` (3.0 s), then leaves in `EXIT` (0.30 s): it fades out and lifts (ease-in).
- When more than 3 show, the oldest leaves in `EXIT_FAST` (0.12 s), so the stack reads as newest-first.
- The stack closes up with a glide (`GLIDE`, an exponential approach, so frame rate does not change its speed).
  Slots are contiguous from the top, so a toast that leaves never leaves a hole.
- The clock is the app's clock. A time that goes backwards or is not finite does nothing.

The core tests check these rules: `at_most_three_are_visible_and_the_newest_stay`,
`a_constant_stream_stays_bounded_for_a_minute`, `a_burst_of_two_hundred_in_one_instant_is_capped`,
`slots_are_contiguous_from_the_top_and_the_stack_closes_up`, and `the_glide_closes_most_of_the_gap_in_half_a_second`.

## Drawing and cost

- Toasts are drawn in the chat's egui pass (`chat_frame`), not in their own. Two `ui.run` calls in one frame
  send font uploads to the wrong pass and panic (`Tried to update a texture that has not been allocated yet`).
- A toast is not drawn while a menu is open, and the stack keeps running on its clock. A notice that
  expires under a menu is gone when the menu closes.
- The ignored bench `toast_draw_cost` in `crates/terrane_app/src/toast.rs` streams a new toast every 0.4 s:
  `cargo test --release -p terrane_app toast_draw_cost -- --ignored --nocapture`. Headless, the draw is about
  0.007 ms of CPU a frame and tessellation about 0.006 ms, against a 16 ms budget.

## Captures

- `toast_stack`: four notices in a row, with the oldest leaving as the newest arrives.
- `toast_burst`: twelve at once, so the cap of three shows.
- `mode_toast`: a real mode change shown through this stack, to compare the spacing against the #130 look.

Run: `TERRANE_CAPTURE=preset:mode_toast,toast_stack,toast_burst xvfb-run -a -s "-screen 0 1280x800x24" ./target/release/terrane_app`.
Output goes to `./captures/`.

## Not yet

- Only mode changes call `notify` so far. Level-ups, milestones and announcements wait for the character
  thread and the story code to call it.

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

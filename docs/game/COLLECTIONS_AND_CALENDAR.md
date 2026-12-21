# Collections, the unlock card and the calendar

Status: as of `main` at c7b50cf (10 Dec 2026). Facts checked by reading the code. Not seen on a GPU or a Mac.

Three Hearthbook things that grew up on 10 Dec: the Collections page (what the player has gathered), the unlock card that
appears when a collection tier is claimed (PR #920), and the Calendar page.

## Collections: the store

- **Store:** `crates/orvale_core/src/gameplay/collection.rs`. It keeps, per item key, the lifetime count gathered, the
  highest tier claimed, and which recipes and buffs the claimed tiers unlocked. Counts never go down: using, crafting,
  selling or dropping an item does not lower its count. Nothing here reads the bag.
- **Mining collectables:** `MINING_ITEMS`, with a tier ladder per item, and `COLLECTION_TIERS` for the tier thresholds.
- **Rewards** (`Reward` in `collection.rs`):
  - `Recipe(key)` unlocks a recipe by its key (see `RECIPES.md`).
  - `Stat { stat, amount }` gives a permanent boost. The stat is one of `MINING_STATS` (four keys, starting with
    `mining_speed`), and `amount` is in whole percent.
  - Stat rewards are not stored. They are derived from the claimed tiers on every load (`pipeline::mining_mods`).
- **Reward page (12 Dec):** a milestone slot opens `BookPage::Reward` (`hub::rewards`), which lists the rows above with
  recipe rows that open in the recipe viewer.
- **Known gap:** the `Reward` docs say no recipe reward is authored yet. I did not check which stat rewards are authored
  in the data, so do not assume a particular tier gives a particular boost without reading the table.

## Collections: the page

- **Data:** `crates/orvale_core/src/hub/collections.rs`. Seven categories: the five button skills, General (items no skill
  owns) and Special (rare drops, guardians and one-offs).
- **Each item** is a slot with its tier (from its count), its ladder, and its family. Found items show their real icon and
  count. Unseen items show their icon greyed out, so the player can see what is still to find.
- **Totals:** found and total items per category and across all of them (`hub/collections.rs`).
- **Drawing:** the Hearthbook's Collections page, in `crates/orvale_game/src/menu/book/`.

## The collection unlock card (#920)

When a tier is claimed, a card shows what it gave. The card is top-middle of the screen (per the PR title; I did not
check the position on screen).

- **Logic, no graphics:** `crates/orvale_core/src/tier_card.rs`. One claimed tier makes one `Unlock` (its item, its tier,
  its permanent buffs and its recipes). A `Queue` shows them one at a time. `timeline` says how far each part has come at
  one moment, and `spark` places a particle.
- **Drawing:** `crates/orvale_game/src/tier_card.rs`. It holds no timing of its own.
- **Timing (seconds, from the constants in `tier_card.rs`):** wind-up `WINDUP` 0.30 (a light line grows from the middle),
  unfold `UNFOLD` 0.34, title and pips `TITLE` 0.50, a reward row every `STAGGER` 0.14, hold `HOLD` 9.0 before it leaves
  on its own, exit `EXIT` 0.40, and `ARM` 0.9: a click in the first 0.9 s is ignored, so the click that broke a block when
  the tier landed does not close the card.
- **Look:** `docs/game/TOASTS.md` (the toast and card style).

## The calendar

- **Rules:** `crates/orvale_core/src/calendar.rs`. Pure rules, no drawing. Events come from the day count alone, so the
  same day always has the same events. The inputs are the world clock (`terrane_core::sky`) and the season names.
  - A **festival** on the last day of each season. `FESTIVALS` has four names, one per season.
  - A **market** every `MARKET_EVERY` days (the constant is 7).
  - A **full moon** every moon cycle.
  - The **first day of a new season**.
  - Crops are not dated, because they grow by minutes (`crops::TICKS_PER_STAGE`). The page shows a ripening note instead.
- **Page (reworked 12 Dec):** `crates/orvale_game/src/menu/book/calendar.rs`. A ribbon of the four seasons (a click shows
  that season's next occurrence, `calendar::grid_for`), the days as a grid (today lit, past days dimmed, festival days
  gold-edged, a diamond per event, a legend), a card for the clicked day (events, a festival's quest link), and a strip
  with the part of day, the moon phase (`calendar::moon`, `MOON_PHASES`) and the wheat note.
- **Clock:** the window sets the world clock each frame (`hub::now`).
- **Not checked:** the length of the moon cycle, and whether every listed event shows at the right day on screen.

## Next improvements

- Author the first recipe rewards, or drop the `Recipe` variant until they exist.
- Check which stat rewards are authored, and write them into this doc.
- Capture the Collections page and the unlock card on the PC (GPU) and the Mac.
- Calendar: capture a full moon and a festival day, which the captures do not show yet.
- The Collections page has no per-item description text, because the game has none. Do not add a description pass without
  Nate's words for each item.

## Update 19 Dec

The unlock card no longer needs a click, is replaced by a newer card, folds away in reverse and has a tier track and a
"next milestone" line. Timings above are out of date: see `docs/game/TOASTS.md`.

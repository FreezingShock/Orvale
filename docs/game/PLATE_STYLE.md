# The plate style

The plate style is the game's second menu style, next to the Options glass (see `ORVALE_LOOK.md`). It is the
look of the chat: a sharp bevelled plate, serif type, a lined border inside each panel, and a gold bar on the
chosen row. Nate picked it for the chat and asked for it to be the second style for the whole game.

Code: `crates/terrane_app/src/menu/plate.rs`. The chat is built from it in `crates/terrane_app/src/chat.rs`. The
toasts (`toast.rs`) and the contents of the Hearthbook (`crates/orvale_game/src/menu/book.rs`) use it too.

## The rules

1. **Bevelled corners, sharp.** Corners are cut at 45 degrees, never rounded. Two sizes:
   - `BEVEL_SMALL` (4 pt): the command box, key badges, lines in the chat.
   - `BEVEL` (6 pt): panels and lists.
2. **Serif type.** Marcellus (`display_font`) for names, tags and key badges. Spectral (`body_font`) for
   everything else. Do not use a sans-serif in this style.
3. **Lined borders.** A panel has a one-point outline on its bevel, and a second line inside it, `LINE_INSET`
   (4 pt) from the edge, in `RULE`. A well (the command box) has only the outline.
4. **Gold bar on the chosen row.** The chosen row is filled in `HAZE`, with a `BAR` (3 pt) Ember bar down its
   left edge. Other rows have no fill.
5. **Hint footer.** A list ends in a footer: a rule across the top and one line of key hints, in `FAINT`, 14 pt.
6. **Shade for fields.** Text entry sits in a well: `SHADE` at 96%, with a `STROKE` outline.
7. **Fade, do not pop.** Every draw call takes `fade` from 0 to 1. A group that leaves fades all its pieces
   together.

## Colours and contrast

All colours are Orvale tokens in `orvale_core::theme`. Contrast against the plate's own fills, measured as WCAG
ratios (AA for body text needs 4.5 to 1):

| Text | Colour | On PANEL | On HAZE | On SHADE |
| --- | --- | --- | --- | --- |
| Chosen label | CREAM | 11.1 | 8.4 | 14.5 |
| Other labels | MUTED | 7.7 | 5.8 | 10.0 |
| Hints, footer | FAINT | 6.5 | 4.9 | 8.5 |
| Gold bar, caret | EMBER | 7.3 | 5.5 | 9.6 |
| Autofill | STONE | 3.9 | 2.9 | 5.1 |

**Rule:** do not put STONE text on PANEL or HAZE. It is for the box only, where it passes.

## Using it

```rust
use crate::menu::plate::{self, col, Item};

// A panel with a list in it. `items` is the visible window and `chosen` is an index into it.
let items: Vec<Item> = options.iter().map(|o| Item { label: &o.name, hint: &o.blurb }).collect();
plate::panel(&painter, rect, fade);
plate::rows(&painter, rect, &items, chosen, fade);
plate::footer(&painter, footer_rect, "Enter choose · Esc back", fade);
```

For a long list, pass `plate::window_start(chosen, len)` as the start of the slice and subtract it from the
chosen index. `rows` draws at most `plate::MAX_ROWS` (6) rows.

Text is laid out once in white and tinted on draw (`plate::text`). This keeps egui's galley cache hitting
during a fade. Do not pass a colour into `painter.text` for text that fades.

## Cost

Measured headless with `cargo test --release -p terrane_app chat_draw_cost -- --ignored --nocapture`. The
numbers are CPU time per frame for the egui run and tessellation, on the build machine (not the PC, and
without a GPU):

| Scene | Before | After |
| --- | --- | --- |
| Eight lines fading | run 0.009 ms, tessellate 0.006 ms | run 0.005 ms, tessellate 0.005 ms |
| Box open, suggestions showing | run 0.010 ms, tessellate 0.012 ms | run 0.010 ms, tessellate 0.013 ms |

The style costs about 0.02 ms of CPU a frame, against a 16 ms budget. Measure again on the PC before
calling it fine there.

## Adopting it

1. Build the screen from `panel`, `rows`, `footer`, `well`, `key_badge` and `text`. Do not paint your own
   chamfers or fonts.
2. Use `theme` tokens for colour and `look::display_font` or `look::body_font` for type.
3. Keep rows at `ROW` (40 pt) and the footer at `FOOTER` (32 pt) unless the screen has a reason not to.
4. Check the contrast table above before adding a new text colour.
5. Capture the screen with a preset and check it at the PC's window size, not only the capture size.

## Toasts

Short notices (announcements, level-ups, milestones, mode changes) use the mode toast's look from
`switcher.rs`: a dark plate with cut corners and a shadow, a gold inner line, a gold diamond between the
tag and the text, and Marcellus type. The rules and the `notify` call are in `TOASTS.md`.

## Not yet

- The title, pause, options and G picker menus are liquid glass by default. Moving them to the plate is a separate
  decision for Nate, not made.
- No animation curves are shared yet. The chat uses ease-out cubic for its box.

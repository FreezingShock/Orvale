# UI and HUD consistency audit (12 Dec 2026)

Scope: menus, Options, Pause, Title, seed, mode switcher, toasts, chat, Hearthbook (all 12 tiles and sample subpages),
Pack faces, item tooltips, station menus (crafting, anvil, enchanting), HUD bars, debug plates, block info, bow scene.
Method: 45 capture presets plus three station scripts at 1280x720 on seed 7 (software GPU, lavapipe), then code greps
against `docs/game/ORVALE_LOOK.md` and `docs/kb/PATTERNS.md`. Contact sheets are in the project folder `ui-audit/`
(not committed: public repo). Not seen on a real GPU.

## Result

The look is consistent. Fonts (Marcellus display, Spectral body, Micro 5 numbers), the sunset palette, glass panels,
section titles (`pack::section_title`) and the shared tooltip plate read as one system on every screen captured. No
"Farcairn" in any user-visible text (two test strings in `seed.rs` hash the word, harmless). `check_drift.sh --strict`
passes with its one known baseline entry.

## Findings

| # | Finding | Evidence | Action |
| --- | --- | --- | --- |
| 1 | The written rule "no text under 14 px" (`theme::MIN_TEXT`, `ORVALE_LOOK.md`) is broken by about 65 literal font sizes of 9 to 13.5, almost all in Hearthbook subpages: `viewer.rs` 18, `book.rs` 10, `calendar.rs` 9, `quests.rs` 6, `talismans.rs` 5, `tier_card.rs` 4, `profile.rs` 4, `companions.rs` 4. 21 of them are 11 or smaller. | grep for `display_font` and `body_font` with a literal under 14 | Decided 12 Dec: leave as is; `ORVALE_LOOK.md` now excepts the Hearthbook |
| 2 | Font sizes are bare literals (12.0, 12.5, 13.0, 13.5 and so on, 30 distinct values) instead of the type scale in `theme.rs` (64, 24, 20, 18, 15, 14). Three more outside the Hearthbook: `hotbar.rs:347` (14.0), `hud/mod.rs:1774` (16.0), `pause.rs:645` (BODY + 3). | grep | Follows from 1 |
| 3 | The reward "+" dark gray (0x55) was defined twice with two spellings, `book.rs` and `rewards.rs`. | grep | Fixed: one `DARK_PLUS` |
| 4 | Capture-only: every capture shows the start-up toasts and the biome card, so they overlap the Pack's header and Profile tile in the shots. In play the block-info chip is hidden while the Pack is open (`block_info.rs` header), so this is capture noise. The biome card can still overlap the Pack for its few seconds. | `hud_book*.png` | Not a bug; clear the toasts in `hud_book` presets next time |
| 5 | Main-page tile names "Recipes", "Level", "Pets" differ from their page titles "Recipe Book", "Hearth Level", "Companions". Intentional (14 px fit), documented in `main_name`. | `book.rs:1278` | Keep |
| 6 | The crafting table opens the Hearthbook Workbench page, titled "Hearthbook", where the anvil and enchanting table show their own names. By design (`station-blocks.md`). | station shots | Nate's choice, low priority |

## Not checked

Real-GPU look, Mac, UI scale other than 100%, 1080p, chest and furnace panels (another thread owns them), sounds.

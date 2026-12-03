# Stat and gear loop design doc

## Made
- `docs/game/STAT_GEAR_LOOP.md`: the design doc. Covers the core, middle, long and season loops, the gear layers with
  example items, the reforge prefix table, all 50 stats in 8 material families, the systems links, the Oak worked
  example, the weak spots and the open questions.
- `memory/decisions/2026-12-03-stat-gear-loop.md`: the approved direction and what is still open.
- Interactive version: the published Artifact "Stat and Gear Loop" (not in the repo). It is built from the same 50-entry
  data as the markdown table.

## Verified
- Artifact rendered in headless Chromium at 1280 px and 390 px. No horizontal page overflow and no console errors.
  The systems map selects and lights its links, the press-ring demo runs, the reforge roll and the example stepper respond.
- Numbers in the worked example were computed in the artifact and match the markdown: 22, 6 and 5 presses.

## Not verified
- Google Fonts (Marcellus, Spectral) was not confirmed as loaded in the sandbox, so the fallback serif may have been shown.
- Balance: none of the numbers have been playtested. Tier distances are not checked against the seed generator.
- Not checked on a phone or a Mac beyond the one emulated width.
- No engine or game code changed. `docs/game/GAME.md` still says "What the game is: Not decided". Update it in the thread that owns game docs.

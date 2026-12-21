# 2026-12-20 Sidebar quest tracker overhaul

## Made
- The info sidebar's QUESTS section shows up to two quests (pin limit is now 2, `quests::MAX_TRACKED`). Each has its own row keyed by the quest, so one leaving folds away while the other stays.
- Smart pick (`InfoSide::quests_shown`, read every quarter second): a quest whose goal total went up in the last 20 s leads (newest first, marked with a pulsing green rising arrow), then the pinned ones in pin order (pin glyph), and the first open quest when nothing else is chosen.
- Look: chapter glyph and chapter colour on the name, goals met as pixel digits ("1/2"), the goal in view with its count in the pixel face (green, gold from 80%, white flash on change), and a bar tinted in the chapter colour (gold when full).
- `Line::glyph()` gives each chapter a glyph code.

## Verified (and how)
- `cargo test --release -p orvale_core --lib` and `-p orvale_game --lib` (new test for the rising pick and the two pins); headless capture `hud_info_side` (/mnt/project-files/quests-overhaul/sidebar/).

## Not verified
- Real GPU look; the rising arrow pulse and the swap animation in motion; a live gather moving a quest to the top.

## Next
- Click a tracker row to open that quest in the Hearthbook.

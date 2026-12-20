# 2026-12-20 Hearthbook Quests page overhaul

## Made
- Quests page rebuilt as an FTB-Quests-style board (`orvale_game/src/menu/book/quests.rs`): chapter list on the left (Journal + 7 chapters with done counts and bars), Journal canvas (pinned, open, done rows with goal bars, wheel scroll, All/Open/Done chips), chapter maps (boxes joined by unlock lines, state-coloured edges, tick/lock/flag marks), and a quest window (giver, words, goals with bars, reward, Track/Untrack, After: jump, Open chapter).
- Pinning: `hub::quests::{track, untrack, toggle_track, tracked, headline}`, at most 3 (oldest drops). `Profile::quest_tracks`, saved as `qtrack <key>` lines (older builds skip them, no version bump). The info sidebar's QUEST row follows the first open pin, else the first open quest.
- New Garden chapter: Old Fennick's questline (Settled Fields, The Far Plots, Scarecrows Facing the Wrong Way, Under the Big Oak), goals are lifetime Collections counts and Farming level.
- `quests::layout(line)` places a chapter's quests on a map (chains left to right; a chapter with no chains is one row). Calendar's festival link opens the quest window (`Book::show_quest`).
- Capture options on `hud_book_quests`: `+chap=garden`, `+win=<quest key>`, `+filter=open|done`.

## Verified (and how)
- `cargo test --release -p orvale_core --lib` (1423 pass incl. layout, pin and save round-trip tests), `-p orvale_game --lib` (40 pass).
- Headless lavapipe captures of Journal, Garden map, Festival row, quest window (shots in /mnt/project-files/quests-overhaul/).

## Not verified
- Real-GPU look; pin flag and Track click not seen in a capture (no scripted-input run); wheel scroll not run.
- The villager crop errands (Hallie, Bertram, Wenna) are not on the page: their taken/hand-in state lives in `villagers::sim`, not in the profile. The parallel quest-save thread should expose it so a Garden "Errands" strip can read it.
- Old Fennick's talk-box story does not yet follow the chapter's quests (dialogue unchanged).

## Next
- Villager errands and Fennick dialogue stages on the board once quest state is saved in the profile.
- Quest markers in the world for pinned quests; Marks as a reward type.

## Follow-up (same day, after #1727)
- Garden chapter shows the three crop errands (Hallie, Bertram, Wenna: crop, count, Marks, taken / handed in x N) from `Profile::villager_bonds` (unsaved mirror of `villagers.txt`, set from `BondKeeper::kept()` in `frame.rs`).
- Old Fennick, once his tale is told, answers "How are the fields?" with a line by how many Garden chapter quests are done (`garden::STAGE`, `Facts::chapter`); the tale no longer starts over.
- Verified: orvale_core and orvale_game lib tests, boundary guard, headless capture of the strip. Not seen: taken/handed-in states on the cards, Fennick's lines in the talk box, real GPU.

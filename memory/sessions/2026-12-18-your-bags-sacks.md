# 2026-12-18 Your Bags page with the Sack of Sacks

## Made
- The Hearthbook's Talismans tile is now **Your Bags** (key stays `talismans`). Its page is a picker: Talismans (the old pouch, now `BookPage::Bags(Pouch)`) or the Sack of Sacks.
- `orvale_core::gameplay::sack`: five sacks (Farming, Flower, Foraging, Mining, Combat), each accepting a fixed list of collection materials (one sack per material). Every material holds 128 at the start. Capacity is `128 * 4^tier` (128, 512, 2k, 8k, 32k, 131k); a sack's tier is the lowest claimed collection tier of its two anchor collections (Farming: wheat + potato, Flower: poppy + sunflower, Foraging: oak log + birch, Mining: cobblestone + coal, Combat: rotting flesh + bone). Tier is derived, never saved.
- Moves: `insert_inventory`, `pickup_all`, `deposit`, `take`. All-or-nothing against the bag's room; nothing is lost on a refusal.
- Save: `sack <key> <count>` lines (old builds skip them, no version bump). `Profile::sacks`.
- Hub pages `hub::bags` (picker, Sack of Sacks, one sack) drawn with the ordinary page grid; `Slot.bag` link. Sack page: a slot per material (empty ones dimmed), count in the tag, click takes a stack, shift-click takes all that fits. Footer has four slots: Back, Close, Insert, Pick Up (Insert/Pick Up on one sack act on that sack, on the Sack of Sacks on all five).
- Capture: `hud_book_bags_pouch`, `hud_book_bags_sacks`, `hud_book_bags_sack_<kind>`, `+sacks` fills demo contents. Pouch script updated for the extra click.

## Verified (and how)
- `cargo test --release -p orvale_core -p terrane_core -p orvale_game`: pass (7 sack tests, save round trip, boundary guard).
- `talisman_pouch.input` run headless: all expects PASS. Captures looked at (headless lavapipe): `/mnt/project-files/your-bags/`.

## Not verified
- Not seen on a real GPU or on the Mac. Click-to-take and Insert/Pick Up are covered by core tests, not by a scripted click.
- The sack icons reuse an item as the tile art (no sack sprite yet).

## Next
- Auto-collect (pickups go straight to a sack) with a per-sack toggle; a Fishing sack; a real sack icon.
- Glyphs (18 Dec, E0B0 to E0B3): Deposit All, Withdraw, Sack of Sacks, Flower. The other sacks use their skill glyphs. Source in `tools/glyphs/new_glyphs.g7`.

## Follow-up (same day, second PR)
- Glyphs E0B0 to E0B3 (Deposit All, Withdraw, Sack of Sacks, Flower); XP glyph E02F redrawn as XP with an underline.
- Sack levels I to VII, one per rarity (Common gray to Divine); capacity 128 x 4^(level-1) up to 524k. Collections earn I to VI (both anchors at collection tier level-1); VII is only the `/sacks <0-7>` cheat (not saved). Level badge is a bevelled, outlined pill in the rarity colour, Micro 5 numerals.
- Your Bags picker has no banner. Not verified on a GPU.

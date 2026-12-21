# 2026-12-20 Quests page audit and polish

## Made
- Audit of the page from 2x captures; fixed what was weak:
  - Plain text: Journal title now carries "N open, N done, N pinned"; rows name the goal they count ("0 / 10 Oak Log"); empty states have an icon, a heading and a line of help (nothing finished / all caught up); chapter titles say "N of M done"; the lock reason is a red banner with a padlock, not a red line.
  - Buttons: the quest window has a gold primary Track (with a pennant), plain Untrack, a "< Previous quest" jump and "Chapter >"; the close button is a painted cross; state, reward and chapter are pills.
  - Layout: map boxes start 24 pt in so labels no longer clip the chapter list; pitch widens to 96 for short chains; each non-Garden chapter has a foot plate (giver, XP bar, "earned / total Hearth XP"); Garden errand cards got the crop icon, giver, "32 Wheat, 5 Marks" and a TAKEN / DONE xN tag (OPEN shows no tag); window height fits its content, with a chapter-colour band on top.
  - Chapter list icons: Hearth uses the Hearth Level glyph, Garden the map pin (Journal and Hearth shared one icon before).
- No behaviour changes: same data, pins and save.

## Verified (and how)
- orvale_core lib (1431) and orvale_game lib (40) tests; release build; headless lavapipe captures before and after (/mnt/project-files/quests-overhaul/audit/).

## Not verified
- Real GPU look; Track click, pinned flag, wheel scroll, TAKEN / DONE tags not seen (capture profile has no pins or villager state); filter chips with real done quests.

## Next
- A scripted-input run (TERRANE_INPUT) that clicks Track and scrolls, once the pc check can run it.

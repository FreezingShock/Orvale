# Session: Hearthbook click check (7 Dec 2026)

## Made
- Nate reported Hearthbook buttons "grayed out and can't click it". Added `docs/workflow/input-scripts/hearthbook_main_clicks.input`: Play, M, then a click on every main-page slot (Your Profile, the 13 cells, Options), each with a shot and Escape to go back.
- Shots and report saved to /mnt/project-files/hearthbook-clicks/.
- No game code changed.

## Verified (and how)
- Headless run on origin/main 9fff5b1 (#437), `xvfb-run` with `TERRANE_INPUT`: every main-page slot opens its page (Profile, Skills, Collections, Recipes, Level, Quests, Calendar, Pets, Talismans, Crafting, Prestige, Warps); Options opens the options menu. Escape returns to the main page.
- Main page: no slot is drawn greyed; no lock icons appear there.
- Greyed-looking items that are by design: Profile page empty gear silhouettes (`gear_slot`, sprite greyed when empty; no click action); Profile skill slots at Lv 0 (sprite greyed, click opens Skills); Hearth Level milestones and Waystone rings still locked (lock icon).

## Not verified
- The GPU look on Nate's PC (headless uses a software renderer).
- Which slot Nate means. The screenshot does not show one greyed main-page slot.

## Next
- Nate to say which slot looks greyed. If it is the empty gear slots or Lv 0 skill slots, decide whether they should look live (not greyed) or stay as silhouettes.

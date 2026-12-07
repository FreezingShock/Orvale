# Hearthbook main page: Your Profile on top, Hearth Level ring in row two

Status: Decided (Nathan, 6 Dec 2026). Supersedes the 4 Dec main-page layout (Hearth Level centred on top, rows of 6, 5, blank, 3).

- **Your Profile** is the one big slot at the top. It shows no Hearth Level: its line says how many pieces of gear are worn,
  and its page has no Hearth Level chip or banner (a test in `orvale_core` checks this).
- **Row two:** Skills, Collections, Recipe Book, Hearth Level, Quests, Calendar, Storage. **Row three:** Companions,
  Talismans, Workbench, Heirlooms. Then a blank row, then Options, Resume, Waystones.
- **Hearth Level** is a ring tile in the middle of row two. The gold ring fills toward the next level (100 XP) and eases in
  from empty each time the Hearthbook opens. Inside the ring: the campfire and the level number. The tile has no label (its
  name is in the tooltip). The XP into the level is in the tooltip. The tile keeps the usual square, hover and shadow.
  Refined 6 Dec after Nathan's review: label removed, ring enlarged, campfire redrawn with crossed logs (#358 was the spacing fix).
- **Hub slots are 96 px with 10 px gaps.** Seven 106 px slots do not fit the 820 px sheet. Pages keep 106 px and 14 px gaps.

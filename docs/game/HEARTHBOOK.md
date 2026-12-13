# Hearthbook: the central game menu ("the hub")

Status: built on main, 4 Dec 2026 (layout in #161); main page re-laid out 6 Dec 2026 (see the decision file), from the mockup Nathan approved (artifact "Orvale Hub Mockup").
Checked with `cargo test -p orvale_core` and headless captures (Linux, lavapipe). Not yet seen on the PC GPU, and the M key
and the animations have not been watched live. M opens it in the world; Esc steps back a page, then closes.

- **Hub:** one centred grid. Your Profile is the one big slot across the top. Below it, rows of 7, then 3, then 3.
  Order: Skills, Collections, Recipe Book, **Hearth Level** (a ring tile in the middle), Quests, Calendar,
  Companions; Talismans, Workbench, **Bestiary** (13 Dec, `docs/game/BESTIARY.md`); Options, Resume, **Map**. Map opens
  the fullscreen world map (no page).
  Heirlooms was removed on 12 Dec. Decisions: `memory/decisions/2026/2026-12-06-hearthbook-main-layout.md`, changed by
  `memory/decisions/2026-12-12-hearthbook-pages.md`.
- **Hearth Level ring:** the tile keeps the usual square and hover. Inside it, a gold ring fills to the next level (100 XP),
  with the campfire and the level number; the XP into the level is in the tooltip. The tile has no label (its name is
  in the tooltip). The fill eases in from empty over 0.9 s after each open. Your Profile
  shows no Hearth Level; its line says how many pieces of gear you wear.
- **Key hints:** two keycaps at the top right show the hub key (M, rebindable) as "Close" and Esc as "Back".
- **Opening and closing:** the sheet rises 16 px and grows from 94% in 0.24 s on open, and closes in 0.16 s. Esc, M and
  Resume play the close animation before the game resumes.
- **Pages:** a back chip, a small icon for the page you are on (with its own tooltip), the title and chips.
  The page is a centred grid of icon slots; hovering a slot shows its details.
- **Skills page (6 Dec):** seven skills, five in the top row and two centred below: Combat, Mining, Foraging, Farming,
  Fishing, Enchanting, Carpentry. Each has its own icon and tooltip. Enchanting and Carpentry have no pad button yet, so
  they stay at level 0. General is a pad family, not a skill, and is not on this page.
- **Skill pages:** a header slot at the top middle (the skill, its level, its blurb), a switcher for levels 1 to 25 and
  26 to 50, and the levels as a snake of five-slot rows. Reached levels are gold, the current one pulses, milestones carry
  the skill's icon. Each level's tooltip lists its bonus, stat, unlock and XP. Decision: `memory/decisions/2026/2026-12-06-hearthbook-skills-pages.md`.
- **Breadcrumb:** every Hearthbook page shows its trail (Hearthbook > Skills > Mining). Parent links go back to that page.
- **Nothing flat:** slots stand on a shadow step with a gradient face, a lit top line and a shaded foot; the
  edge turns gold on hover, the slot lifts, and a gold bar grows under it. Every sprite (40, in
  `orvale_core::hub::sprites`) is drawn with a dark outline, a lit top-left edge and a shaded bottom-right edge,
  with no dark box behind it.
- **Tooltips:** a bevelled plate with a gold outer border, an inner lined border and a gold bar down its left
  side. They unroll from the top, fade and slide in (0.2 s), restarting for each slot. They follow the cursor and flip
  to the left or above near a screen edge.
- **Page changes** rise and fade into place (0.24 s). Nothing slides sideways.
- **Look:** the sheet is liquid glass (style 1); everything on it is the plate style (style 2).

**Hearth Level** is the one level across the game: Hearth XP from stat levels (10 each), new materials (5),
collection tiers (15) and gear worn (20); 100 XP per level (`HEARTH_XP_PER_LEVEL`). All numbers are placeholders.

Code: data, sprites and page content in `crates/orvale_core/src/hub/` (no drawing, tested); drawing in
`crates/orvale_game/src/menu/book.rs`, inside the Pack (M opens the Pack on the book, E on gear and crafting). Systems not built yet (quests, companions, waystones, heirlooms, the
calendar clock) show their designed content as locked slots. There is no live player profile yet, so the
game shows a fresh one; captures use a sample. Capture presets: `hud_book`, `hud_book_<page>`,
`hud_book_track_<skill>` (and `_2` for levels 26 to 50), `hud_book_swap_<percent>`, with `+tipN` to open slot N's tooltip or `+tiphead` for the header icon (see
`docs/REFERENCE.md`).

## Recipe viewer (10 Dec 2026)

- **Home:** the Recipe Book tile opens a search box, a "Starred" chip, and the skill categories. Typing swaps the categories for a results grid (nine across, two rows; the wheel scrolls). Enter opens the first hit.
- **Item page:** an item card on the left (a large icon, rarity with seven tier pips, kind, a skill chip in the skill's hue, a star, and a one-line summary: how it is made or found, and how many recipes use it). Tabs: **Made** (how it is crafted, smelted or alloyed, with a pager when there are several ways), **Used** (what it goes into), **Raw** (the raw materials of the whole tree, whole runs). Ingredients are slots: click one to open its page. "N in bag" is green when you have enough, red when not. "To the Workbench" lays the recipe out on the Workbench grid.
- **Back** climbs the trail of items you followed, then the Recipes page; Esc clears a typed search first. A recipe slot in a skill category also opens its page.
- **Survival vs Creative:** survival lists only items the player has met (the same unlock set as the Recipes categories); a craft the player cannot see yet is counted ("N more recipes to find as you gather their materials"), not shown. Creative lists everything.
- **Stars:** saved as `favourite <key>` lines in the player file (no version bump).
- **Options search:** a search for an item name in the pause menu's Options lists it under "Recipes"; Enter closes the menus and opens the book on that item (`recipe_hits.rs`, `Act::OpenBook`). Not offered on the title.
- Code: data in `orvale_core::hub::viewer`, pages in `menu/book/viewer.rs`. Decision: `memory/decisions/2026/2026-12-10-recipe-viewer.md`.


## Quests, Calendar and reward pages (12 Dec 2026)

- **Quests:** a board of 14 quests from six villagers (Elder Maren, Wren, Tobin, Ida, Old Hale and the festival board) and
  a card for the chosen one. A goal is a lifetime Collections count or a skill level, so a quest is done the moment its
  goals are met; nothing is handed in or saved. Some wait on an earlier quest; the four festival quests open only in their
  season. Each done quest adds its reward to Hearth XP (a sixth Hearth Level source). Slot edges: open yellow, done green,
  locked red. Data `orvale_core::hub::quests`; page `menu/book/quests.rs`.
- **Calendar:** a ribbon of the four seasons (click one to show it, today marked), the season's days (festival days gold,
  event marks with a legend), a card for the chosen day (events, and a festival's quest, which opens on the Quests page),
  and a strip with the part of day, the moon's phase and the wheat note.
- **Reward pages:** a Collections milestone slot and a skill level slot open a page with the step's big icon, arrows to
  the step before and after, its progress bar and every reward on its own row (stats, recipes that open in the viewer,
  Hearth XP, named unlocks, the skill's per-level bonus). Data `orvale_core::hub::rewards`; page `menu/book/rewards.rs`.
- Companions: see the next section.

## Companions (12 Dec 2026)

Nate: "pets is revamped to be like the talismans almost". The Pets tile opens the Companions page.

- **Items:** 12 companions (`Layer::Companion`), two per skill (General, Foraging, Mining, Farming, Fishing, Combat),
  Common to Legendary: Hearth Cat, Cairn Owl, Ember Fox, Moss Tortoise, Burrow Hedgehog, Deep Mole, Meadow Bee,
  Harvest Hen, Pond Frog, River Otter, Ridge Wolf, Ember Drake. Each is a code-built voxel critter
  (`orvale_core::companion_forge`). Until critters roam the world, each is befriended at the Workbench with its
  favourite treats (its recipe, filed under its skill in the Recipe Book).
- **The pen:** the Talismans pouch's machinery, switched by `Profile::pouch`: no slots, sorted rarest first, shift-click
  or drag in and out, 6 places to start (+3 a step later, the Hearth Level 12 milestone names it).
- **At your side:** only one companion counts, the one picked in the pen (a click brings it along or sends it back; the
  first one in comes along by itself). A companion in the Pack lends nothing.
- **Levels:** 1 to 50. The one at your side takes every press's skill XP in its skill (a General one takes all of it).
  Level n needs 10 x n(n-1)/2 XP, times 1.25 Uncommon, 1.5 Rare, 2 Epic, 3 Legendary. XP is kept per companion key,
  so a level survives a trip to the Pack. Stats grow evenly from level 1 to 50; two perks per companion add a stat at
  their level. Its stats count as `Source::Companion` (a breakdown part like Talismans).
- **Page:** pen on the left (gold ring and level numbers), the one at your side on the right: model, name, rarity and
  skill, level and XP bar, stats at its level (perks added in), the perks open or locked. The tooltip shows its level,
  perks (locked ones marked) and lore. Data `orvale_core::gameplay::companion`; page `menu/book/companions.rs`.
- Save lines: `companion`, `companion_room`, `companion_xp`, `companion_active`. Script: `companions.input`
  (`expect side <item|none>`). Not built yet: a companion drawn following you in the world (entities come later).

# 2026-12-10 Document today's systems

Docs-only session. No game code changed. Scope from the coordinator: document the 10 Dec systems so future threads know
where they live, how to extend them and what is still weak. The testing and performance passes Nate asked for are other
threads; this one did not run benchmarks.

## Made
- New docs: `docs/game/ICONS_AND_TEXT.md` (icon set, codes, sizes, Micro 5, chat palette),
  `docs/game/TOOLTIPS_AND_ATTRIBUTES.md`, `docs/game/COLLECTIONS_AND_CALENDAR.md`, `docs/game/RECIPES.md`,
  `docs/game/FACES_AND_BLOCK_MENUS.md`, `docs/game/STAIRS.md`, `docs/engine/GROUND_BLEND.md`, `docs/kb/app/launch-splash.md`.
- Updated: `docs/game/FOLIAGE.md` (new Leaves section), `docs/game/README.md` (rows), `docs/INDEX.md` (area rows),
  `docs/kb/MODULE_MAP.md` (new section "Added 10 Dec 2026"), `docs/kb/PATTERNS.md` (icon, number, colour codes, recipes,
  containers, unlock card, calendar).
- Each doc has a Not verified section and a Next improvements list.

## Verified
- Read the code for every fact: constants, enum values and function names were grepped on `main` at c7b50cf.
- `sh tools/check_drift.sh --strict`: no new problems (1 known, in the baseline).
- Backticked paths in the new docs checked with a shell loop: all resolve after three shorthand paths were made full.
- No game code changed, so no build or test run was needed for docs-only.

## Not verified
- Nothing was seen on a GPU or a Mac. Every visual claim is from code only.
- Ability, gem and lore tooltip sections: rechecked after #918 (they exist in code, empty for every item). The tooltip doc is updated.
- Profile slot size: code says 2 pt; commit f719ed0 says 3 pt. Code is the source.
- Ingot and alloy recipes ("metal forge") and furnace use: not found in code.
- Ground blend: memory says sides and bottoms carry the blend; `blend.rs` says grass-type blocks never spill down a side.
- Calendar moon cycle length and the festival on screen.

## Mismatches found (left for code PRs)
- `crates/terrane_app/src/menu/tooltip.rs` line 19 comment says "two points a cell"; `HEAD_PX` is 1.0.
- `tip::Content.footer` is built but not drawn (the drawn tooltip uses header pills). Kept for the tests.
- `profile_page.rs` attribute names and values are placeholders until Nate sets the attribute model.
- `collection.rs`: no recipe reward is authored yet.

## Recheck after #918 (merged to main 06:34 UTC, after this branch was cut)
- #918 added the rarity corner ornaments (`hud_tip_frame.rs`), optional gem, ability and lore sections (empty for every
  item, a test checks it), the removal of the LEVEL line, and skill glyphs E050 to E054 on the profile tiles.
- The first draft of the tooltip doc said those sections were missing. That was wrong for `main` at 2f394e2. The doc is
  updated in this PR (merged `main` into the branch).

## Next
- Decide the ground blend default with a PC GPU run (`blend-ground` captures are the reference).
- Fix the stale tooltip comment and decide the `footer` field (small code PR).
- Get Nate's attribute model and ability/gem/lore intent before any tooltip drawing work.

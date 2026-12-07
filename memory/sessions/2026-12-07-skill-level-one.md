# Skill pages start at Lv 1 (7 Dec 2026)

## Made
- `Ledger::skill_progress` (`buttons/mod.rs`) returns the shown level. An untrained skill is Lv 1 with `(1, 0, 75)`: 0 into the 75 XP for Lv 2. Above 0 XP the raw thresholds are unchanged.
- `hub/skills.rs`: `level()` returns the shown level for every skill, including the ones with no button yet. `track()` marks levels at or below the shown level Reached (green), and the level above it Current (yellow). Removed `LevelState::Next`, since Current now means "next".
- Skill page tooltip and the Skills overview read the same values through these helpers. Profile slots show `shown_level` (`book/profile.rs`).
- Collections "Trained" count uses raw XP, so a skill is trained only once it has XP. The Skills tile's "Total Level" label uses the shown total.
- Gameplay is unchanged. Gates, perks and the Mining bonus still read the raw level (`skill_level`, `profile_page::level`).

## Verified
- `tools/quiet.sh test-orvale-core cargo test -p orvale_core`: 537 passed.
- `orvale_game` and `terrane_app` tests: 2 and 241 passed.
- `cargo check --workspace --all-targets`: same 11 warnings as main.
- Headless capture `hud_book_track_mining` on Xvfb with Mesa lavapipe, before and after (`/mnt/project-files/fix-skill-level-1/`). Before: Lv 1 gold, level 2 red. After: level 1 green, level 2 yellow.
- Tests added: `every_skill_starts_at_level_one`, `level_one_is_reached_and_level_two_is_next_at_the_start`, `the_track_follows_the_shown_level`, and extra `skill_progress` asserts at 0 and 25 XP.

## Not verified
- GPU-only rendering: captures used a software renderer. The PC run after merge should confirm the green/yellow colours on the Hearthbook.
- Windows and Mac builds (CI).
- Hearthbook screens other than Mining were not captured.

## Next
- Nate to confirm the Current-as-yellow rule holds at higher levels (e.g. Lv 7 shows 1-7 green, 8 yellow). The rule is applied uniformly, so this is a judgment call that may need a tweak.

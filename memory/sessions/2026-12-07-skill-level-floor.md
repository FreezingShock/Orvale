# Every skill starts at Lv 1 (7 Dec 2026)

## Made
- `buttons::shown_level(level)`: 0 reads as Lv 1, every other level reads as itself. `Ledger::shown_total_level()`: the six shown levels added up.
- Shown at: Skills page slot header and "Level" line (`hub/skills.rs`), Skills tile "Total Lv" and "Highest" (`hub/mod.rs`), Skill level line and the skill number in the Skills menu (`terrane_app/src/app/character.rs`), the Profile skill slot "Lv" label (`orvale_game/src/menu/book/profile.rs`).
- Blurbs for Enchanting and Carpentry: "stays at Lv 1 until then".
- Test `every_skill_shows_at_least_lv_one`.

## Decisions (mine, coordinator's rule)
- Only the label changes. XP thresholds, tier gates (`opens_at` 0/3/8/14), perk values and track marks still use the earned level, so nothing unlocks or grows at a different XP.
- Consequence: the first 25 XP shows Lv 1 and the number does not move until 25 XP. Lv 2 still needs 25 XP total, as before. If Nate wants the first XP step to visibly change the number, that is a different option: shift the whole curve by one, and then the gates and the tier text must shift too. Not done.
- No save format change. XP is what is stored; the level is derived. So the migration has nothing to do.

## Verified
- `cargo fmt --all -- --check`: clean.
- `tools/quiet.sh core-tests cargo test --release -p orvale_core`: all suites pass, 0 warnings.
- `cargo check --release -p terrane_app --no-default-features`: passes (includes `character.rs`).

## Not verified
- `orvale_game` (`profile.rs` label edit) does not compile here: the sandbox has no ALSA dev headers (`alsa-sys` build fails) and `apt` cannot find the package. The change is one `format!` call, checked by reading.
- Nothing seen running. The Skills page and Profile labels are not looked at.

## Next
- Decide the curve question above with Nate if he wants the first step to be visible.

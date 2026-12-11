# Biome card shows on every entry (8 Dec 2026)

## Made
- Why it showed once: `COOLDOWN` was 90 s per biome, and `GAP` (6 s) silently dropped any card within 6 s of the last.
  The card also lived only 3.25 s (`HOLD` 2.4 s), so it read as "once and a bit".
- `orvale_core::biome_entry`: `COOLDOWN` 90 -> 15 s; `GAP` and `last_card` removed (a new entry replaces the card on
  screen); `HOLD` 2.4 -> 3.4 s. `DWELL` (2 s) kept, so a border flicker still shows nothing.
- Tests in `biome_entry.rs` updated for the new rules, plus `a_border_pacing_inside_the_cooldown_shows_one_card`.
- `docs/game/BIOME_CARD.md` corrected (its timeline said 3.65 s; the code was 3.25 s; now 4.25 s).
- Scripted input `docs/workflow/input-scripts/biome_card_cross.input`: stands the player at 12 points 250 blocks apart,
  two shots per stop.

## Verified (and how)
- `tools/quiet.sh biome-test cargo test --release -p orvale_core --lib biome`: 13 pass.
- `cargo build --release -p orvale_game -p orvale_launcher --locked`: builds on Linux.
- Headless run under Xvfb (software rendering), seed 7: `TERRANE_INPUT=.../biome_card_cross.input` with cheats on.
  Cards showed for Steppe, Forest, Desert, Autumn Woods, Beach, Highland, Marsh, and Forest again 15 min later.
  Report and sheet: /mnt/project-files/biome-entry-fix/.
- A first flight script (forward flight with shots) did not cross any biome; it was removed.

## Not verified
- Not walked in play by a person, and not on a GPU (Windows or Mac). Feel of the 15 s cooldown and 3.4 s hold is untested.
- Cards replace each other with no queue; a fast run through three biomes shows only the last one in its window.

## Next
- Nate walks a border on the PC: check the card stays readable and a border does not spam.
- If replacing mid-card looks abrupt, give the old card a short fade-out before the new one.

# 2026-12-14 attribute, skill and level cheat commands

## Made
- `/attribute give|set|clear [stat] [amount]` and `/attribute list`: any attribute, any amount, negatives fine, `clear` alone clears all.
  Stat names are the lower-case stat name with underscores (`crit_chance`), tab-suggested from the stat registry.
- `/skill give|set|clear|xp <skill> [n]` for the six button skills and Enchanting; `/level give|set|clear|xp [n]` for player XP level. `xp` adds raw points. Existing `/xp N` unchanged.
- Given attributes live in `Profile::cheat_stats`, added to `stats::totals` and `breakdown` as `Source::Cheat`, so they take effect everywhere the totals are read. Not saved (saves don't matter; a load starts clean).
- Logic in `orvale_core/src/cheats.rs`; parsing in `commands.rs`; app arms in `chat_keys.rs`. All need Allow cheats.

## Verified
- `cargo test -p orvale_core --lib`: 1094 pass, including new parse and cheats tests (totals feed, breakdown, clear, skill and level moves).

## Not verified
- terrane_app and orvale_game do not build in the cloud (ALSA), so those edits are compiled by CI only. Not seen running in game.
- Level-up notices/rewards come from the app diffing levels, assumed to fire after a command set; unchecked.
- Sweep (#1375) not rebased in; stat keys come from the registry so it appears automatically.

## Next
- Check in game: `/attribute give reach 5`, open the profile page breakdown, `/skill set mining 20`.

## Follow-up (same PR): icons and colours
- Suggestion rows for `/attribute <op> <stat>` and `/skill <op> <skill>` show the stat's or skill's glyph and name in its colour (`cheats::row_accent`, `plate::Item::accent`). Confirmation lines colour the name via `&` tags; System chat lines now parse tags. No inline icon in the chat line itself (egui text cannot hold a pixel glyph; would need a reserved gap).
- Confirmation lines also start with the glyph (marker `\u{2}a:key\u{2}`, `cheats::split_icon`, chat.rs reserves 20 pt).
- Not compiled here (ALSA) and not seen running; check the rows' icon spacing on a real run.

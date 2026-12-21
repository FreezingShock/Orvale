# 2026-12-15 Chickens and pigs

## Made
- `Kind::Chicken` and `Kind::Pig` (creatures/mod.rs), rigs `look::chicken` / `look::pig`, hen coats, drops, `farm_share` spawn table.
- Items: raw/cooked chicken and pork, egg (data, collections, smelting, rarity, item_look, recipes sources, creative list).
- Bestiary entries and glyphs E0A7/E0A8, six creature sounds, `/summon` choices, preset `mob_farm` (also in gpu_look_pass.ps1).
- Decisions: chicken Bestiary colour Aqua, pig LightPurple (pink-ish); new sound keys placed after the interface ones so no old key moves.

## Verified
- `cargo test --release -p terrane_core -p orvale_core` pass (incl. boundary guard); `cargo check --workspace --tests` clean on Linux.

## Not verified
- Never seen running or on a GPU: model look, wing flap direction, pig stance, sound character, spawn density.
- Mac build not run (CI will).

## Next
- Run `mob_farm` and `mob_wild` on the PC; tune after seeing them. Hens could lay eggs on a timer; pigs could follow carrots later.

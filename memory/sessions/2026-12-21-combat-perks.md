# Combat perks (21 Dec 2026)

## Made
- `orvale_core/src/perks.rs`: the perk table (level, wording, numbers) and the guard rule. Only built perks are listed.
- Five Combat perks at levels 3, 6, 9, 12, 15: Steady Guard, Cleaving Finisher, Parry, Shockwave, Return to Sender.
- The Combat skill page shows them in place of the old promised unlocks. `Creatures::stun`, `Arrow::returned`.

## Verified
- `cargo test --release` for `orvale_core` and `terrane_app`; `orvale_game` builds on Linux.

## Not verified
- None of the perks has been played. No GPU or Mac run.

## Next
- Fishing perks, then Farming (Replant and Wide Reap wait for the Reap PR; bonus Reap is a `Part` in `stats::skill_parts`).

# Hearthbook Skills from the button line (4 Dec 2026)

## Made
- The button ledger lives in `Profile` (`profile.buttons`), so the Hearthbook reads it; the player save writes it.
- Skills page: the six button skills (General, Farming, Foraging, Mining, Combat, Fishing) with level, XP to next,
  presses and stat count. Total level and the Skills tile badge and tooltip use them. Max skill level 100.
- Hearth Level gains a source: 10 Hearth XP per button skill level.
- The old per-action Skills slots (Chop and so on) are gone from the Skills page; their level tracks still exist
  (capture `hub_track_chop`) but nothing links to them now.

## Verified (and how)
- `cargo test -p orvale`; headless capture `spawn+hub_skills` and `spawn+hub_level` checked by eye.

## Not verified
- Real GPU and real play.

## Next
- Per-skill level tracks for the button skills (what each level gives). Press sound. Tiers.

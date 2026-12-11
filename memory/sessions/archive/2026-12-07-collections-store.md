# Collections store: lifetime counts, claimed tiers, unlocks (7 Dec 2026)

## Made
- `gameplay/collection.rs`: `Collections` store. Lifetime count per item key, highest claimed tier per item, and sets of unlocked recipe and buff keys. `COLLECTION_TIERS` and `collection_tier` moved here; `hub` re-exports them.
- `record(key, n)` returns the tiers newly claimed, so the reward pass can grant them. `settle()` claims tiers the counts already reach (run on every load).
- Hooks: press yields (`Profile::press`, the Ok arm of the yield) and every-Nth-press drops. Ground pickups do not count, so a dropped item picked up again is not counted twice.
- Collections page counts (`hub/collections.rs` rows) and the Tiles "found"/"tiers" now read the store, not the bag.
- Save format v5: `collect <key> <count> <tier>` lines and `unlock recipe|buff <key>` lines. Migration v4 to v5 seeds each material's count from its bag total (sum over stacks), so nobody's collection drops to zero on upgrade.
- Tests: lifetime counting, multi-tier claims, settle after restore, saturation, collections round trip, the v2 fixture (now seeded), the v4-to-v5 step inside the migration chain.

## Decisions
- Counts are lifetime and never lowered by spending, selling or dropping. Matches "statistics" in Nate's brief.
- No reward is applied yet: every item's ladder is still empty in `hub/collections.rs`, and recipes are not gated. So unlock sets stay empty in play. The store is ready for the reward pass.
- Permanent stat totals are not stored; they are to be derived from claimed tiers when the reward pass lands. Not written yet.
- Recipe and buff IDs are strings, not a registry index, until a buff table exists.

## Verified
- `tools/quiet.sh core-tests cargo test --release -p orvale_core`: 416 passed, 0 failed, 0 warnings.
- `cargo fmt --all -- --check`: clean.
- `cargo check --release -p terrane_app --no-default-features`: passes.

## Not verified
- `orvale_game` does not build here (ALSA headers missing). Nothing in it uses the changed names, checked by grep.
- A real save from main loaded in the game. Only the fixture test covers the v5 seed.
- Nothing seen running; the Collections page numbers are not checked on a screen.

## Next
- Ledger migration and the legacy `buttons/<seed>.txt` file (retire after the save write).
- Reward pass: fill the ladders, then apply recipe unlocks and derive stat totals from claimed tiers.
- In-memory XP unit, then dirty tracking.

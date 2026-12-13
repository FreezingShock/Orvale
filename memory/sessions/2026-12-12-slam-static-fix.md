# 2026-12-12 Slam cancelled in release: move sets are statics
## Made
Every `[Move; N]` const in combat_moves.rs and sword_ability.rs is now a `static`; the app compares sets by address (`attack::same`), and a const array is a fresh copy per use in release. Test a_set_has_one_address.
## Verified (and how)
orvale_core tests pass. PC thread verified the slam dives, lands and hits (16.5) with static.
## Not verified
Abilities (Cleave, Frostfall, Wildstep) on the PC.
## Next
Pitfall: never compare const slices by pointer.

# 2026-12-13 Combat feel tune (hit-stop, knockback, time to kill)
## Made
`orvale_core::combat_feel` (hit-stop, knockback weight, time-to-kill helpers and a table test), setting `combat_feel`
("Weighty hits", Options > Controls), wired into `creature_strike`, `creature_slam_hits` and the slam landing stop.
`docs/game/COMBAT_NUMBERS.md` has the measured time-to-kill table and the numbers changed. Damage and health are untouched.
## Verified (and how)
`cargo build --release -p orvale_game` and `cargo test -p orvale_core -p terrane_core` pass headless on Linux.
## Not verified
Nothing played or seen on a GPU. Whether 0.09 s kill stops or the zombie's 0.75 push feel right is a live call. Bow
numbers are table-derived; bow code not touched.
## Next
PC feel check (fast-click a zombie, slam onto a sheep, shoot a deer); Nate's call on tier-curve flatness (see doc).

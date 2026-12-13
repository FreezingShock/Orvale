# Save-lines check (13 Dec)
## Made
- Test in signs_text.rs: fresh world folder reads as no signs, empty world round-trips, written signs.dat reads back, cut-short file errors.
## Verified (and how)
- `cargo test -p orvale_core --lib signs_text`: 7 passed. Talisman lines already round-trip in save/codec.rs tests.
## Not verified
- Bestiary, banner and hearth_find lines are not on main (PRs 1305/1308/1298 open); their own PRs need the same empty-world check.
## Next
- After those merge, add the same load-from-empty test for each.

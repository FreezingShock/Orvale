# Player save bench baseline (7 Dec 2026)

## Made
- `crates/orvale_core/src/bin/savebench.rs`: times the player save codec on a full player (36-slot bag, hotbar, gear, XP on every stat, press counts, button ledger, 64 ground drops). Run with `cargo run --release -p orvale_core --bin savebench`.
- `docs/plans/player-data-store.md`: baseline numbers added.

## Verified
- `tools/quiet.sh savebench cargo build --release -p orvale_core --bin savebench`: builds, 0 warnings.
- `cargo fmt --all -- --check`: clean.
- Baseline run on this Linux cloud box (4 logical cores, Intel Xeon 2.10 GHz), 2000 rounds: encode body 18.6 us, encode file 44.0 us, decode 46.4 us, file 3811 bytes.

## Not verified
- Numbers from Nate's PC or Mac. This is a 4-core cloud box, so treat it as a relative baseline only.
- Disk write time (not benched; `write_player` is not in the loop).

## Next
- PR 3 candidate: dirty tracking. The bench says the autosave encode costs about 44 us every 30 s, so this is not a performance need yet. Its value is correctness and clarity.
- The v4 merge of stat XP (f64) and the button ledger (u64) needs a decision on units before it is coded. Not started.
- Legacy `buttons/<seed>.txt` retirement: needs a rule for when to rename the file, so a crash cannot lose the import.

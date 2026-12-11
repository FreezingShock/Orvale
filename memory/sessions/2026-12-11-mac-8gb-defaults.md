# 2026-12-11 Mac 8 GB defaults
## Made
Default auto_battery_saver false; test battery_saver_is_opt_in_by_default; decision note.
## Verified (and how)
See PR checks (cargo test orvale_core).
## Not verified
Nothing run on a Mac. Chunk budget and memory toggles not changed.
## Next
Mac check when awake: edit settings.txt to turn saver off, compare fps; try the three toggles on the Mac and compare captures.

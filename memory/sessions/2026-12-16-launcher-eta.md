# Launcher update ETA (16 Dec)
## Made
- `orvale_launcher/src/eta.rs`: countdown in m:ss from the last 8 updates (`target/update_times.tsv`: download s, build s, crates), corrected live by crates compiled; smoothed so it falls 1 s per s and never jumps up (slows to half speed if the estimate grows).
- `process::run_streamed` returns the crate count; the update records its timings.
## Verified
- `cargo test -p orvale_launcher`: 13 pass (4 new eta tests). Not run in a live update; not seen on screen.
## Not verified
- Accuracy against a real PC/Mac update; first update uses defaults (6 s download, 120 s build, 60 crates).
## Next
- Check the countdown on the PC after a few updates; tune the 0.5 slow-down.

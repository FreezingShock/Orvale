# Perf audit after the 11-12 Dec features (12 Dec 2026)

## Made
- `docs/audits/AUDIT_FEATURES_PERF_2026-12-12.md`, `soundbench` bin, REFERENCE row.
- `Audio::warm_up(ready)`: the sound clip warm-up (808 clips, 0.91 s, was 0.20 s) waits for `near_done` or 25 s.

## Verified (and how)
- Callgrind generate+mesh 109.50G to 106.23G Ir (-3.0%); launch_smoke load times equal within noise; `cargo check --release -p orvale_game`.

## Not verified
- Warm-up timing (no audio device on the cloud box); anything on a GPU; the PC jobs in section 5 of the audit.

## Next
- Queue the PC jobs. Ask Nate before any change to the synth maths (not bit-exact).

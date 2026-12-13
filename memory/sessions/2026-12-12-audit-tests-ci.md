# Audit of tests, scripts and CI (12 Dec 2026)

## Made
- #1147: runs on main are no longer cancelled; core-tests is one cargo run. Decision file included.
- Test `every_preset_name_loads` (capture.rs), bed_sleep.input first wait 12 s, audit page `docs/audits/AUDIT_TESTS_CI_2026-12-12.md`.

## Verified (and how)
- Preset test passes locally (release, Linux). bed_sleep passes headless with the 12 s wait (3 PASS, exit 0).
- Timings from `gh api` run logs and local `cargo test` timings.

## Not verified
- Windows and Mac timings of anything; the effect of #1147 on run times and cancelled counts (needs a few merges).
- The rest of the 124 input scripts; only a first batch was run headless (see audit page).

## Next
- Recount cancelled main runs; read the GPU-check report for bed_sleep and containers_furnace; `wait_title` script command.

# Sound mix audit (12 Dec 2026)

## Made
- `examples/sound_levels.rs`: offline level measurement of every clip (CSV).
- Trims: zombie and sheep sounds about -5 to -7 dB (`creatures::level_trim`), hover +6 dB.
- `docs/audits/AUDIT_SOUND_MIX_2026-12-12.md` with findings; reel and CSVs in /mnt/project-files/sound-audit/.

## Verified (and how)
- Before/after CSV diff: only the 7 intended sounds changed. No clip clips. `cargo test -p orvale_core --lib`.

## Not verified
- Nothing heard on speakers. Rain not on main (PR #1123), not measured. Mix peaks when sounds overlap not measured.

## Next
- Nate's listen; ambient LEVEL and bed loop length go to the weather thread.

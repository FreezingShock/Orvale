# 2026-12-11 Options overhaul (part 1)

## Made
Options page rebuilt around a `Def` table: icons on tabs, Performance tab, preset row, group headings, tips on hover, inline search, bind rows that no longer run under their buttons. New settings and `perf_env`.
## Verified (and how)
`cargo test` for `menu::options` (3) and `perf_env`; headless lavapipe captures of every tab and `find_sky`, `find_minimap`, `find_jump` (viewed).
## Not verified
Real GPU, Mac, the settings applied at launch in a real run, hover tips, slider drag with the new label inset.
## Next
Pause, time, season and seed pages; icon buttons that expand; menu transitions.

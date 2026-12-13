# Incremental release builds

Status: accepted (12 Dec 2026)

`[profile.release] incremental = true`. PC bench on main 80fa9a5a, updating 5 commits: release build of orvale_game
17.3 s before; with incremental, 19 s cold and 5.3 s warm. Spawn frame time unchanged (3.455 ms p50 on both).
Set in Cargo.toml rather than only in the launcher, so the start scripts and the launcher share one profile and
never force a full rebuild of each other's output. Opt out with CARGO_PROFILE_RELEASE_INCREMENTAL=false.
Pull: 0.47 s, so a shallow fetch is not worth losing tags and history. Launcher RAM: 98.6 MB working set, 119 MB peak.

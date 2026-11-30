# 2026-11-30: spawn view and paving at every level (thread `Overhaul the starting village`, branch `claude/spawn-village-view`)

Made
- `village::spawn_view`: the start pose is 27 blocks south-west of the cairn, 14 above the plaza, looking at it.
  `main.rs` takes its start position, yaw and pitch from it (three lines).
- `village::surface` and `terrain::column_with`: the plaza's paving is set on the column top, so it shows at every level
  of detail. The landmark pass never reached the ground layer at levels 2 and up (cell centres at odd heights), so the
  column top showed through as sand or dirt.
- Tests: `spawn_view_is_clear_and_the_paving_shows_at_every_level` (sight line clear on seeds 1, 2, 7, 99, 2026;
  paving Cobble at levels 0 to 3).

Verified
- Probe before the fix: plaza top at (5, 5) read Sand at level 2 on seed 1, Dirt at level 2 on seed 2, Snow at
  level 2 on seed 99 (`lod_top` probe). After the fix the test passes at all four levels.
- `cargo test --release -p terrane_core`: 12 pass.
- `cargo build --release -p terrane_app`: builds on Linux.
- The old camera at (-52, ground+16, -52), on the same five seeds: the sight line reaches the plaza with no block in
  the way. The coordinator's "dark block" was not reproduced on current main.
- Plaza ground is never 47: `spawn_ground` is at least SEA + 6 = 53, so the sand was the coarse-level paving, not a
  beach classification.

Not verified
- Not seen running. No window, no GPU. The new start view is not looked at in a render.

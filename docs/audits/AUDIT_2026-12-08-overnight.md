# Audit: overnight sweep, 7 to 8 Dec 2026

Scope: open PRs and CI after the 7 Dec merges, the save codec, the engine boundary list, duplicated helpers, and git hygiene.
Method: read and grep only, plus GitHub check runs. Nothing run on the PC or Mac.
Builds in this container: not run. CI results are the only build evidence.
Supersedes the stale items in `AUDIT_2026-12-07-merges-437-484.md` (listed below).

## Corrections to the 7 Dec audit

- **Redstone alias (was item 1, "Broken"): already fixed on main.** `ALIASES` in `crates/orvale_core/src/save/codec.rs:140`
  maps `redstone_dust` to `redspark_dust`, and a load test covers it (around line 1212).
- **Stale "redstone" text in `gameplay/stat.rs` (item 2): gone.** No `redstone` string remains outside the alias and its test.

## Findings

1. **Duplicate `bevel_points` (launcher and app).** `crates/orvale_launcher/src/ui.rs:422` and
   `crates/terrane_app/src/menu/plate.rs:45` are byte-identical in body. Both call `terrane_core::chamfer::chamfer_corners`.
   They cannot share one function without a crate both can see. `terrane_core` has no egui, so the shared home would be a new
   small egui crate. Not a quick cleanup; Nate's call.
2. **`chamfer_points` and `chamfer_band` in `terrane_app/src/menu/look.rs`** (lines 148 and 252) overlap `plate.rs`. Safe
   to collapse onto `chamfer_corners` as a pure-geometry change, with its tests kept. Not done here: menu code is an active area.
3. **Boundary list: 27 `KNOWN_BREAKS` entries and 11 `S2_TRACKED` pairs** (`crates/terrane_core/tests/boundaries.rs`).
   Both only shrink. No new engine file names the game.
4. **Save format is at `VERSION = 5`** with 4 migration steps (`save/codec.rs:43`). Any stored-data rename needs an
   `ALIASES` row, as the redstone rename shows. Checked: no version drift.
5. **Capture presets.** `terrane_app` has 8 preset functions. A new preset should reuse these before adding one.
6. **`unwrap_or_default` in 17 files.** Mostly on file reads; not audited line by line. Low priority.

## Git health

- Merged this session: #497 (capture pose tags), #501 (pack profile gear art), and main at `7247238`.
- Tags: every merge on main has a tag. `v0.2.106` is on `c75e19f`, the last tagged commit before `7247238`, which is
  checked below.
- Open and parked: #469 (draft, block menus), #76 (draft, fine water), #250 (Mac updater, not on auto-merge). Nate's call.
- Branches with no open PR: 31 remote branches. A merged-PR lookup on each tip found a merged PR for 11 of them. The
  other 20 have no merged PR at their tip, but squash merges make that check unreliable. Nate should review and delete these
  by hand. Known strays: `claude/repo-cleanup`, `claude/launch-splash`.

## Not verified

- Build and test results for the new main commits beyond CI.
- Whether the 20 branches with no merged PR hold unmerged work.
- Performance on the PC or Mac.

## Next

- Nate: decide #469, #76, #250, and the branch deletions.
- Nate: decide whether `bevel_points` gets a shared egui crate.
- Collapse `look.rs` chamfer helpers in a small PR once the menu thread is idle.

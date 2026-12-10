# Test and perf pass on today's features (10 Dec 2026)

Scope: everything merged to main on 10 Dec, PRs #871 to #922. Thread: "Test and perf-check today's features".
Machine: cloud Linux box, 4 cores, 15 GB RAM, software GPU (lavapipe, Xvfb). Not Nate's PC: GPU and real frame times are not measured here.

## Made
- #928 (merged): the launcher bench test `a_strong_pc_runs_medium_then_high_and_gets_high` expected `view_distance = 8` for High. #887 set High to 10, so clean main failed. The test now reads `Preset::High.values()`.
- Captures under /mnt/project-files/test-today/ (8 PNGs, lavapipe, 1280x720) and bench outputs (bench_seed7_*.txt).
- This log, with the PC run list below.

## Verified (how)
- `cargo build --release -p orvale_game -p orvale_launcher --locked`: passes (9 warnings, none new in this pass).
- `cargo test --release -p terrane_core`: passes, boundary guard included.
- `cargo test --release -p orvale_launcher`: 6 passed after #928.
- Headless captures (`TERRANE_CAPTURE=preset:hud_tip,hud_tip_tool,hud_book,hud_creative,hud_pack,block_gallery,leaves_close,blend_side,spawn`, 1280x720, Xvfb): all 24 pictures written. Looked at tooltip, Hearthbook home, creative menu, unlock card, leaves close-up, blend side view.
- Scripted input (`TERRANE_INPUT`, seed 7, private XDG_CONFIG_HOME with cheats = true):
  - collection_unlock_card: 6 PASS, 0 FAIL (card opens at tier 1 and tier 2, click dismisses it, Hearthbook key opens Collections).
  - hearthbook_main_clicks: 2 PASS, 0 FAIL; the run walks every Hearthbook page (profile, skills, collections, recipes, level, quests, calendar, pets, talismans, crafting, prestige, warps, options) and ends clean.
  - creative_tabs: 2 PASS, 0 FAIL (armour and special tabs captured).
  - hub_tooltip_skills: no checks in the script; shot and log only.
- Whole-view bench, seed 7, radius 6 (`cargo run --release -p terrane_core --bin bench -- 7`). Quads are deterministic, so they are the trustworthy part:

| Measure | Before #869 (88c2663^) | Now (c7b50cf) | Change |
| --- | --- | --- | --- |
| Quads, Fancy whole view | 2,036,375 | 2,093,997 | +57,622 (+2.8%) |
| Vertex data | 186.44 MiB | 191.71 MiB | +5.3 MiB |
| Shell quads | 240,332 | 274,590 | +34,258 (+14%) |
| Cutout quads | 634,142 | 658,162 | +24,020 (+3.8%) |
| Water quads | 168,032 | 168,030 | 0 |
| generate, 3,056 chunks | 3.709 s | 3.682 s | noise |
| mesh_seams, 3,056 chunks | 4.631 s | 4.971 s | +7%, wall clock, ~30% noise on this box |

Quads by leaf quality now: fast 1.63M, balanced 1.81M, fancy 2.09M. Fancy is 28% above Fast.

## Not verified
- Idle RAM and frame time with menus open and closed. Lavapipe frame times are not usable: the unlock-card run logged 543 ms per frame. Heap numbers from the mem log are view-dependent and only show the shape of the growth (heap_live 313 MB, pool_gpu 455 MB at 33 s with 3,644 chunks).
- Blend mesh cost (+15% measured earlier). Blend lives in `terrane_app` mesher, so `terrane_core` bench does not measure it.
- Per-frame allocation in the tooltip. Candidate found by reading only (see Next).
- Any GPU look at leaves or blend. The headless leaves close-up shows large blocky yellow tufts and sky through gaps; the blend side view shows white speckle along the coast. Both need Nate's eye on the PC.
- Wall-clock perf: needs Callgrind Ir counts or repeated runs. valgrind is installed, not yet used in this pass.

## Next
- Candidate, not done (hud_tip.rs belongs to the tooltip thread): `hud_tip.rs` measures tooltip width with `layout_no_wrap` per stat row on every frame the tip is up, and builds `format!` labels per set row. Cache the measured width per item key. Owner should take it.
- Leaves: the leaf thread must score the new Fancy quad growth (+2.8%, shell +14%) against the comparison sheet before merging more leaf work.
- Blend: measure `TERRANE_BLEND=1` against off on the PC with the mesh timer (`TERRANE_BLEND=1` logs in mesher.rs).

## PC run list (Nate's PC, one job at a time, close the game first; Nate's settings must not be touched)
Run through the thread "Run pending GPU checks on the PC". Use a temp settings folder for scripts (`APPDATA` pointed at a private folder with `cheats = true`), never the real settings.txt.
1. `cargo test --release -p orvale_launcher`: expect 6 passed (the #928 fix on Windows).
2. Captures, 1280x720: `TERRANE_CAPTURE=preset:hud_tip,hud_tip_tool,hud_book,hud_creative,hud_pack,block_gallery,leaves_close,blend_side,spawn` with `TERRANE_CAPTURE_SIZE=1280x720`, output in `captures\`. Then `preset:leaves_30,leaves_80` for the leaf A/B (#880).
3. Scripted input: `TERRANE_INPUT=docs\workflow\input-scripts\collection_unlock_card.input`, then `hearthbook_main_clicks`, `creative_tabs`, `hub_tooltip_skills`. Expect the same PASS counts as above. Output in `TERRANE_INPUT_OUT=target\pc-out\<name>`.
4. Memory, menus closed vs open: `TERRANE_MEM_LOG=target\pc-out\mem_<name>.log` with the game running 60 s idle, then 60 s with the Hearthbook open, then 60 s with the creative menu open. Compare `heap_live_mb`, `pool_gpu_mb` and `rss_mb`.
5. Frame time with the creative menu open: `TERRANE_FRAME_LOG=target\pc-out\frames_<state>.log` in the same three states. Nate reported 9 to 17 fps with the creative menu open (9 Dec); this is the number that settles it.
6. Blend A/B: a run at spawn with `TERRANE_BLEND=1` and without, frame log and F3 counters.
7. Bench on the PC: `cargo run --release -p terrane_core --bin bench -- 7` and `parbench -- 7 1,2,4,6,8,12,16,24` (write the core count down).

Note: gpu-check-inputs.md says a script with no PASS or FAIL line fails the check; `hub_tooltip_skills` has none and should be given one before the PC check uses it.

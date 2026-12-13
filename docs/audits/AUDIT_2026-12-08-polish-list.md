# Audit: what to audit, refine and polish, 8 Dec 2026

Scope: the 7 Dec merges (tooltips #593 and #594, profile #590 and #592, carpentry #582, rivers #585, world border #579, creative menu #556, waypoints #565 and #567, lantern #569 to #577), open PRs, CI config, and the tests that CI runs.
Method: read and grep only. No code changed. `cargo test` for `terrane_app` was attempted and could not run in this container (the ALSA system library is missing), so every test claim below is from reading the code.
Earlier audits (`AUDIT_2026-12-07.md`, `AUDIT_2026-12-08-overnight.md`) are not repeated, except where a finding has changed.

Ranked by risk first, then by cost. Sizes: S is under a day, M is one or two PRs, L is a multi-PR refactor.

## 1. Most tests in the app crates never run in CI (risk: high, size: S)

- **Weak:** `.github/workflows/ci.yml` runs `cargo test` for `terrane_core`, `orvale_core` and `orvale_launcher` only (lines 69, 71, 95, 112). `terrane_app` and `orvale_game` tests are not in CI. That covers about 250 `terrane_app` tests, the `orvale_game` menu tests (for example `book.rs:2151`, "every page and level track draws with tooltips inside the screen"), and the HUD layout tests.
- **Why it matters:** a layout or tooltip regression on `main` passes all three required checks. Nobody sees it until a PC run. The 7 Dec tooltip PRs were verified only by hand-run tests.
- **Fix:** add `cargo test --release -p terrane_app -p orvale_game --locked` to the `app-windows` and `app-macos` jobs, with `--skip` for the bench-style `#[ignore]` tests (item 5). Check the added minutes on the runner before merging.
- **Not verified:** whether these tests pass on current `main`. Nobody has run them in CI, so the first run may show failures.

## 2. Seven 7 Dec visuals have never been seen on the GPU (risk: high, size: S, Nate's PC)

- **Weak:** `memory/` open-questions lists most 7 Dec visuals as unseen on GPU: the map, armour models, item style, tooltips, the lantern.
- **Why it matters:** headless captures miss GPU-only bugs (the rule in project memory). The tooltip toolkit, the profile and the lantern changed the most pixels.
- **Fix:** one PC run of `scripts/gpu_check.ps1` with the presets for those areas, with Nate's game closed (the settings rule). Report what it shows. No code change needed.

## 3. Tooltip painters still live outside the new toolkit (risk: medium, size: M)

- **Weak:** #593 made `terrane_app/src/menu/tooltip.rs` the one toolkit, and its own note says the creative tab label is not on it. Seven functions in six files still draw their own layer and frame:
  - `hud/mod.rs:1796` `show_empty_tip`, and `hud/mod.rs:1827` `show_tip` (the hotbar tip)
  - `hud/pack.rs:877` `bag_tooltip`
  - `orvale_game/src/menu/creative.rs:179` `label_tip`, and `creative.rs:537` `trash_hint`
  - `orvale_game/src/menu/book.rs:1762` `tooltip` (its own `Order::Tooltip` layer, `book.rs:1786`)
  - `terrane_app/src/app/character.rs:1649` `button_tip` still uses `tooltip_plate` by hand next to the toolkit calls
- **Why it matters:** this is the "multiple tooltip painters" problem Nate saw. Each one has its own follow, fade and layer rules, so the same hover can look different in the Pack, the hotbar and the creative menu.
- **Fix:** route each through `menu::tooltip` (follow, header, rows, rule). Do the hotbar and Pack first, since they are the most used. One PR per file, since the creative and book files are owned by other threads.

## 4. The Pack's hotbar clearance test hard-codes the hotbar geometry (risk: medium, size: S)

- **Weak:** `hud/pack.rs:1003` the test `the_pack_clears_the_hotbar_at_common_sizes` computes the hotbar top as `h - 12.0 - 64.0`. The module exports `HOTBAR_RESERVE = 96.0` (`pack.rs:85`), and `panel_rect` uses that number. The test and the layout can disagree and both still pass, or the test fails for the wrong reason.
- **Why it matters:** this is the test that the 1280x720 case belongs to. If it ever fails, the failure may be the test's copy of the numbers, not the layout.
- **Fix:** have the test read `HOTBAR_RESERVE` and the hotbar's own constants, not literals. Keep the four sizes.

## 5. Eleven `#[ignore]` benches never run (risk: medium, size: S)

- **Weak:** `light.rs:312` and `:364`, `tests/light_window.rs:79` and `:86`, `toast.rs:150`, `chat.rs:396`, `hud/model.rs:723`, `hud/mod.rs:2519` and `:2727`, `placement.rs:736`. They are draw-cost and light benches with no assertions, and nothing runs them.
- **Why it matters:** the load and draw-cost numbers in the perf notes come from hand runs. A slow draw path can land with nothing to catch it.
- **Fix:** move them to a `benches/` target or a `TERRANE_BENCH=1` gate, and run them once in a non-required CI job. Keep them out of the default test run.

## 6. Two chamfer and bevel helpers still duplicate `chamfer_corners` (risk: low, size: S)

- **Weak:** `orvale_launcher/src/ui.rs:422` `bevel_points` and `terrane_app/src/menu/plate.rs:48` `bevel_points` have the same body. `terrane_app/src/menu/look.rs:148` `chamfer_points` and `:252` `chamfer_band` overlap them. All of them wrap `terrane_core::chamfer::chamfer_corners`.
- **Why it matters:** a fix to one bevel will not reach the others. The overnight audit flagged this too; the state is unchanged.
- **Fix:** collapse `look.rs` onto `plate.rs` as a pure-geometry change, keeping the tests. The launcher copy needs a shared egui crate, which is Nate's call.

## 7. Two large files hold most of the menu and HUD logic (risk: medium, size: L)

- **Weak:** `terrane_app/src/hud/mod.rs` is 2,800 lines. `orvale_game/src/menu/book.rs` is 2,235, `terrane_app/src/app/character.rs` is 2,247 and `orvale_launcher/src/main.rs` is 2,168.
- **Why it matters:** these files are the reason merges conflict. The 7 Dec tooltip PR touched `hud/mod.rs` by 173 lines, and two threads cannot own it cleanly.
- **Fix:** split `hud/mod.rs` into the hotbar, tip and vitals modules first (the tips move with item 3). Do the rest later, one file per PR, while no other thread is on it.

## 8. Two egui and wgpu versions in one workspace (risk: medium, size: L, decision needed)

- **Weak:** the game is on `egui = "0.31.1"` and `wgpu = "24.0"` (`terrane_app`, `orvale_game`, `terrane_ui`, `terrane_props`). The launcher is on `eframe = "0.37.0"`. Open draft #591 moves the game to egui 0.37 and wgpu 30.
- **Why it matters:** the launcher and game build two copies of egui and two style layers, which is one reason the bevel code is duplicated. The project rule keeps wgpu at 24 until the app is confirmed running on the PC, so #591 needs the PC run first.
- **Fix:** Nate decides the upgrade order. Either finish #591 after a GPU run, or hold it. Do not merge it on CI alone.

## 9. Launcher splash fix still waits on a PC run (risk: medium, size: S)

- **Weak:** the splash change (#489) broke launch on Windows and was reverted (#496). The fix sits on `claude/window-visible-fix` and needs a PC run before it lands (project memory, 7 Dec).
- **Why it matters:** the launcher is the first thing a player sees. A broken start blocks everything else.
- **Fix:** rebase the branch on `main`, run `scripts/update_and_run.bat` on the PC, then open the PR. Nate approves the PC run.

## 9b. Docs drift: a superseded design doc is still cited (risk: low, size: S)

- **Weak:** `docs/game/STAT_GEAR_LOOP.md` no longer exists, but code still cites it. `orvale_core/src/gameplay/data.rs:3` says the numbers are placeholders for "the balance pass (`docs/game/STAT_GEAR_LOOP.md`)". Fourteen references in code and docs point to it. Project memory marks that design as superseded.
- **Fix:** point each reference at `docs/game/GAME.md` or the live balance doc, and add one line in the boundary or docs check that fails on a cited path that does not exist. `docs/INDEX.md` itself checks clean.

## 10. "Farcairn" still appears in a live doc comment (risk: low, size: S)

- **Weak:** `orvale_shell/src/theme.rs:2` says the look "was called Farcairn". The project rule says never write Farcairn in new text. This is old text, but it is in the code a new reader reads first.
- **Fix:** keep the history in the docs, and reword the comment to "formerly the Farcairn look" or drop it. The `docs/game/BRAND_DIRECTIONS.md` title is history and can stay.

## 11. Balance numbers are placeholders across five files (risk: low now, size: Nate-sized)

- **Weak:** `gameplay/stat.rs:102` (XP curve `40 × L²`), `gameplay/sets.rs:110` (armour piece numbers), `gameplay/data.rs:221` (sword power), `buttons/mod.rs:215` and `:281` (button gains and gates), `hub/mod.rs:317` (collection tiers). `unwrap_or_default` appears in 17 files, mostly on file reads, not audited line by line.
- **Why it matters:** players will feel these numbers, and they are not a code bug. Changing them without a plan means a rebalance across five files at once.
- **Fix:** Nate writes the numbers. Then one PR per system, each with a test that pins the table.

## 12. Remote branches with no open PR (risk: low, size: S, Nate's hand)

- **Weak:** the overnight audit counted 31 remote branches, 20 with no merged PR at the tip. Known strays: `claude/repo-cleanup`, `claude/launch-splash`, `claude/slot-painter-dedupe`.
- **Fix:** Nate deletes them by hand. Claude's proxy refuses branch deletes.

## Not verified

- No test run in this container. `cargo test -p terrane_app` needs the ALSA system library (`alsa.pc`), which is missing here. Items 1 and 4 are read from code only.
- Whether the 7 Dec tooltip and profile captures look right on the GPU (item 2).
- Frame cost of the five tooltip painters in item 3. They are not benched.

## Next

- Nate picks the items. Suggested order: 1, 2, 4, then 3.
- Item 1 and item 4 can be one small PR once Nate says go, since both touch the test setup.
- Item 8 waits on Nate's decision, and item 9 waits on a PC run.

## Status, 8 Dec (after Nate's picks)

Each line: state, PR, how it was checked.

- **1. App-crate tests in CI: done in #612 (CI pending on merge).** Locally on Linux: `terrane_app` 247 passed, 5 ignored; `orvale_game` 12 passed. Windows and macOS runs come from CI.
- **3. Tooltip painters: partly done.** The Hearthbook blurb uses the toolkit's timed reveal, pill label, row size and title rule (#651, merged; captures in `/mnt/project-files/hearthbook-tooltip/`). The hotbar and empty-slot tips are drawn by the game behind `TipSource` (#652, merged; the drawing lives in `orvale_game/src/hud_tip.rs`). Still outside the toolkit: `creative.rs` `label_tip` and `trash_hint`, `character.rs` `button_tip`. Those files belong to other threads.
- **4. Pack hotbar test: done in #612.** The test now uses the real hotbar glass panel (`hud::hotbar_rect`). It found a real 2 px overlap at 1280x720 (Pack bottom 634, hotbar top 632). Fixed with a 20 px bottom pad. Checked by the unit test only; no capture yet. Needs a PC look.
- **5. Ignored benches: needs Nate.** Question: run them in a non-required CI job, or keep them manual?
- **6. Chamfer helpers: done in #614 (terrane_app).** `plate::bevel_points` removed; `look::chamfer_points` is the one copy. Verified: `terrane_app` 247 passed. The launcher copy stays until a shared crate exists.
- **7. Large files: partly done.** The item tooltip code left `hud/mod.rs` in #652 (now in `orvale_game/src/hud_tip.rs`). The rest of `hud/mod.rs` (about 100 game references) still needs splitting, so its KNOWN_BREAKS entry stays.
- **8. Egui 0.37 upgrade: owned by its thread.** #591 (draft). Its PC check failed on pause, season pills and the button line. Not touched here.
- **9. Splash fix: owned by the PC thread.** Needs a real-window launch with Nate clicking Play. Not launched from here.
- **9b. Docs drift: open.** Fourteen references to `docs/game/STAT_GEAR_LOOP.md` remain.
- **10. Farcairn: done in #612.** `theme.rs` no longer names the old look. History stays in `updates.tsv` and the decision files.
- **11. Balance numbers: questions for Nate** (listed in the project thread).
- **12. Remote branches: list below.** The proxy refuses branch deletes from Claude. One branch is fully contained in `main`: run `git push origin --delete claude/lantern-light-clamp`.

### Remote branch list (64 branches, from `gh` pull request lookup)

- **Merged PR, branch tip has later commits.** Check each before deleting: `fix-launcher-help-text furnace-stage0 lantern-glow-tune launcher-overhaul morning-fix nearest-first-opaque options-menu paths-around-water project-thread-1ahlop project-thread-1u513f project-thread-30rqkg project-thread-54bhv9 project-thread-7odqgh project-thread-8f60oj project-thread-8qpo23 project-thread-8y1g1c project-thread-cy0z4d project-thread-dhnibq-2 project-thread-jv3hsd project-thread-v0bc79 project-thread-xktdgg stamina-bar-sharp-179659543219170 leaves-biome-grass` (all under `claude/` except the last).
- **No pull request, or closed without merging. Keep until you recognise them.** `buttons-save block-art-fast-cells capture-determinism flowing-water hud-known-breaks launcher-memory map-anim meadow-copses noise-batch project-thread-1h02v3 project-thread-68dj2w project-thread-be9u2g project-thread-bq0rew project-thread-f4s0fp project-thread-kcchae project-thread-lqshyg project-thread-mkgtt7 project-thread-pxu5yp project-thread-x3edh0 s3-mesher-plants title-polish world-map-views-1796634557 farming-tilled-water frame-time-readout hearthbook-gray-overlay leaf-seam-toggle lighting-lod-fades perf/build-speed underwater-depth-fog` (all under `claude/` unless shown; `perf/` and the rest as written).
- **Keep, these hold open work:** `claude/launch-splash` and `claude/window-visible-fix` (the splash fix, item 9), and `claude/repo-cleanup` (listed as a stray in the 7 Dec notes; check first).
- **Open pull request. Keep:** `armour-health-first creative-retro-lesson polish-chamfer-helpers polish-farcairn-pack-test project-thread-dzov3z project-thread-fq7tuw project-thread-nty4yd project-thread-ut1zms`.

## Not verified in this status

- Captures done under Xvfb with Mesa lavapipe (software GPU, not Nate's PC): items 3 and 7 (hotbar tips, max one channel value difference from before) and the Hearthbook blurb. No GPU or PC run yet for items 3, 4 (pad change), 6 and 7.

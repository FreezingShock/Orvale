# Launcher and developer tooling: work plan (written 5 Dec 2026)

Status: plan only. Decisions recorded 5 Dec 2026 (see Decided below). No code is in this change.

Each item below is written so a later thread can pick it up cold: what to add,
how, what it looks like, how to test it, and which files it owns. Base: `origin/main` at 812bb7f (#324).

Items are numbered L (launcher) and D (developer tooling). Each has a size: S (under half a day), M (a day or two), L (more).

## Ground truth (checked on 812bb7f)

- Launcher: `crates/orvale_launcher/src/`. `main.rs` (2037 lines) holds the window, the four sheets (`Sheet::Settings`,
  `Updates`, `Latest`, `Help`), the five-shot carousel (`SHOTS`), the Play button and the RAM read. `ui.rs` holds the drawn
  widgets: stone sliders, block buttons, gears, chevrons, the sunset background. `process.rs` runs `git` for status and
  update, and streams the output. `single.rs` keeps one launcher open. `worlds.rs` lists the saves folder.
- Window: 960 x 700 start, 960 x 640 minimum. `REPO` points at the GitHub repo. Handover to the game waits up to 20 minutes.
- Settings live in `crates/orvale_shell/src/settings.rs` (`vsync`, `fullscreen`, `fov_deg`, `view_distance`, `detail_levels`,
  `mouse_sensitivity`, and the rest). That file is owned by the game thread, not the launcher.
- Crash path: `orvale_game` calls `orvale_core::start_error::install_panic_hook()` and writes `last_error.txt`. The launcher
  reads it only for a leftover error at start.
- Benches in `crates/terrane_core/src/bin/`: `bench`, `parbench`, `regionbench`, `cachebench`, `worldmap`, `foliagesheet`,
  `lodsheet`, `treesheet`. `docs/INDEX.md` also names `propbench` and `orvale_core::digest` (`cargo run --release -p orvale_core --bin digest`).
- Capture presets: `presets()` in `crates/terrane_app/src/capture.rs`. Driven by `TERRANE_CAPTURE`.
- CI (`.github/workflows/ci.yml`): jobs `changes`, `core-tests`, `app-windows`, `app-macos`, `lint`. Digests are **not** run in
  CI. The app jobs build with `cargo build --release -p orvale_game -p orvale_launcher --locked`.
- Scripts: `scripts/update_and_run.bat` (stamp check, `git switch main`, pull, build, run), `scripts/update_and_run.sh` (no stamp, always
  builds), `Orvale.command`, `Orvale.vbs`, `tools/memory_index.sh`, `tools/make_shortcut.ps1`.

## Launcher

### L1. Update status that says what is new (S)
- **Add:** on the main card, show "N commits behind main" and the newest three commit titles, plus the date of the last
  successful update. The feed is already in `process.rs` (`fetch_and_count`, `Status`) and the `Updates` sheet.
- **How:** keep `git fetch` off the UI thread (it already is). Parse the commit subject, and keep the PR number when it is
  there (`(#324)`) so the list reads as "PR 324 Plan the stability...". Store the last update time in the launcher's own
  settings file next to the game's, not in the game settings.
- **Look:** Orvale look, the existing stone card style, Spectral body text, one line per commit, gold for the newest.
- **Test:** unit tests for the subject-parsing function (PR number present, absent, very long, non-ASCII). Run in CI by
  `cargo test -p orvale_launcher`.
- **Owns:** `crates/orvale_launcher/src/process.rs`, `main.rs` (Updates sheet only).

### L2. News and version panel (M)
- **Add:** the `Latest` sheet becomes a news page. Three sections: the latest release notes (PR titles since the last
  tagged build), a Versions list (short hash, date, game version if tagged), and a link to the GitHub compare view.
- **How:** version = `git describe --tags --always`. Every merge to `main` gets a version tag (D11), so the list is
  one row per tag. Do not invent a version number on the game side. Show at most 20 entries and use the existing `PAGE`
  paging. Before D11 lands, fall back to the short hash plus commit date.
- **Look:** cards from `card()`, a version number in `VERSION_NUMBER` ember, the hash in `VERSION_ID` grey, the newest
  entry tagged "Latest".
- **Test:** pure function that groups commit titles into entries; a snapshot-free test with fixed input lines.
- **Owns:** `main.rs` `latest_body`, `process.rs`. Depends on the tag policy.

### L3. Quality presets on the settings sheet (M)
- **Add:** three buttons above the sliders: Low, Balanced, High (decided 5 Dec: three presets). Each sets `view_distance`, `detail_levels`, `vsync` and
  `fov_deg` to a fixed set. Changing any slider afterwards shows "Custom".
- **How:** the preset table lives in `crates/orvale_shell/src/settings.rs` (game-owned), and the launcher only reads it. Ask
  the menus thread to add `Settings::preset(Quality) -> Settings` and a `matches_preset()` check, then wire the buttons in
  `settings_body`. Use the same numbers as the bench table in `docs/engine/PERFORMANCE.md`; do not invent new ones.
- **Look:** a row of three `block_button`s, the active one gold, the others grey, one line like the option rows in the
  game menus.
- **Test:** unit test that each preset is inside the slider ranges (for example `view_distance` even, 2 to 12).
- **Owns:** `main.rs` `settings_body`. Shared: `crates/orvale_shell/src/settings.rs` (game thread; coordinate first).

### L4. Crash report card (M)
- **Add:** when `last_error.txt` exists at start, show a card "Last run stopped" with the reason (first 6 lines), the
  time, and three buttons: Copy report, Open logs folder, Dismiss. Dismiss moves the file to `last_error.old.txt`.
- **How:** read the file the game already writes. Scrub the Windows and macOS home folder from the text before it is
  shown or copied (replace the user name with `<user>`). Copy uses egui's clipboard. Open logs uses the existing
  `game_path` helper plus the OS file opener.
- **Look:** the `alert` icon in the card title, ember text for the reason, the same card as Updates.
- **Test:** unit test for the scrubber (Windows path, macOS path, no path, path inside a word).
- **Owns:** `main.rs` (card), new `crates/orvale_launcher/src/report.rs` (scrubber, file moves).

### L5. Back up saves before an update (S)
- **Add:** a "Back up saves" button in the worlds area. It copies `saves/` to `backups/saves-<UTC time>/`. Before an
  update runs, do an automatic backup of the save folder, and keep the last five.
- **How:** plain file copy in `worlds.rs`, using the same folder names. Never delete a save file in this item. Pruning
  only removes whole old backup folders. Show the backup size before copying, and refuse if the disk has less free space.
- **Look:** the `sheet_button` style, a single line with the size and time.
- **Test:** a test on a temp folder: copy, then prune to five.
- **Owns:** `worlds.rs`, `process.rs` (update hook).

### L6. Launcher and GPU check line (S)
- **Add:** a line under the status: "GPU: <adapter name>, backend <Vulkan|DX12|Metal>", or "GPU: not checked yet".
- **How:** the game writes the adapter it used to a small file at start. The launcher reads it. Do not start wgpu inside
  the launcher. This ties to the start-failure messages in #308 and the plan in `docs/plans/stability-next.md`.
- **Look:** a small grey line in `VERSION_ID` colour, under the Play button.
- **Test:** unit test that an empty or malformed file shows "not checked yet" and does not crash.
- **Owns:** `main.rs` (one line). Game side (`orvale_game`) writes the file: owned by the game thread.

### L7. Keyboard and focus pass (S)
- **Add:** Enter plays (when no sheet is open), Esc closes the open sheet, Tab moves between the sheet buttons, arrow
  keys move the carousel.
- **How:** check `ui.input` in `Launcher::update`. Use `egui::Id` focus ordering. No new dependency.
- **Look:** a focus ring in gold, two pixels, following the block button edge. Only visible when the keyboard is used.
- **Test:** a headless test is not practical; check by hand on Windows and Mac and write the result in the PR.
- **Owns:** `main.rs` (input handling).

### L8. Layout tests at the window sizes that matter (S)
- **Add:** tests that compute layout rectangles at 960 x 640 (minimum), 960 x 700 (default), and 1000 x 1400 (tall, the
  case in `project files/launcher-resize`). Fail if the Play button or any text row leaves the window.
- **How:** move the rectangle math from `Launcher::update` into a pure function that takes the window size and returns
  rects. Test the function, not egui.
- **Look:** no visual change. The output stays the same; the test pins it.
- **Owns:** `main.rs` (refactor), `ui.rs` (pure helpers only).

### L9. Carousel shots from real captures (M)
- **Add:** the five carousel shots are regenerated from capture presets, so the launcher shows the current game.
- **How:** D2 writes the PNGs to `crates/orvale_launcher/assets/shots/` (at 880 x 600). The `SHOTS` constant names
  them. The launcher loads them with `include_bytes!`. Keep the files under 300 KB each. Never commit the reference frames
  from the @cezoram_ clips.
- **Look:** the same frame, same slide timing (`SLIDE_SECS` 6, `FADE_SECS` 1).
- **Test:** a test that each file in `SHOTS` exists and decodes (`decode_shot`).
- **Owns:** `main.rs` (`SHOTS`), new `assets/shots/`. Depends on D2.

### L10. Mac parity for the launcher (S)
- **Add:** the same version line, backup, and crash card on macOS. Check `Orvale.command` and `scripts/update_and_run.command` use
  the same update path as the Windows script (D1).
- **Owns:** `process.rs` (platform branches only), `*.command`.

## Developer tooling

### D1. Stamp and worktree guard for the shell updater (S)
- **Problem:** `scripts/update_and_run.sh` has no build stamp, so it always rebuilds (slow). `scripts/update_and_run.bat` runs
  `git switch main`, so it breaks inside a worktree.
- **Add:** a stamp equal to `git rev-parse HEAD` in `target/`, the same as the `.bat`. Refuse to run when `git rev-parse
  --git-dir` points into `worktrees/`, with a message saying to run it from the main checkout.
- **Test:** run it twice on a clean clone (second run must skip the build); run it inside a worktree (must refuse).
  Record both outputs in the PR. Run on Mac (`scripts/update_and_run.sh`) and, by the coordinator, on the PC.
- **Owns:** `scripts/update_and_run.sh`, `scripts/update_and_run.bat` (guard only), `scripts/update_and_run.command`.

### D2. One command for captures and a contact sheet (M)
- **Problem:** capture runs produce loose PNGs. Reviewing a run means opening each file.
- **Add:** `tools/capture.ps1` and `tools/capture.sh`: take a list of presets, run `TERRANE_CAPTURE=preset:...`, write
  to `captures/<short-hash>/`, then make one labelled contact sheet `captures/<short-hash>/sheet.png` with the preset
  name under each frame. The sheet is what gets posted to the project chat (six at most per post).
- **How:** a small Rust bin for the sheet, `crates/terrane_app/src/bin/contactsheet.rs`, using the image crate that
  `terrane_app` already depends on. Add no new dependency. The script only calls the game and the bin.
- **Look:** dark blue-purple background (never black), Marcellus labels in the Orvale look, 2 px gaps.
- **Test:** run on Linux with lavapipe (`docs/REFERENCE.md`) for two presets; check the sheet by eye and write what you
  saw. PC run after merge.
- **Owns:** `tools/capture.*`, `crates/terrane_app/src/bin/contactsheet.rs`. Reads `capture.rs` (shared, do not edit).

### D3. Digest check in CI (S)
- **Problem:** the rule "the world must not change" is checked by hand. CI does not run the digest.
- **Add:** a `core-tests` step that runs `cargo run --release -p orvale_core --bin digest` and diffs it against
  `docs/engine/DIGESTS.txt` (committed, seeds 7, 2026, 1). A change in output fails the job unless the PR also updates
  that file and says why.
- **How:** check first that the digest runs in CI time (measure in a PR). Put the expected file under `docs/engine/`, so
  a docs-only PR can still update it. Note that a docs-only PR skips the app jobs, not `core-tests`.
- **Test:** a deliberate change in a throwaway branch must fail the step.
- **Owns:** `.github/workflows/ci.yml` (one step in `core-tests`), `docs/engine/DIGESTS.txt`.

### D4. CI time baseline and cache check (S)
- **Problem:** there is no recorded time per job, so no one can say whether CI got slower.
- **Add:** a table in `docs/plans/launcher-devtools.md` (update when run) with the last 10 runs per job: median and max.
  Pull it with `gh api repos/FreezingShock/Orvale/actions/runs` and `.../runs/<id>/jobs`.
- **How:** check whether `ci.yml` caches Cargo (`Swatinem/rust-cache` or equivalent). If not, add one keyed per job
  and OS. Do not change the `--locked` flags. Split `lint` into its own job only if it is on the critical path.
- **Test:** a PR that touches only `ci.yml` runs the app jobs; compare median times before and after on three runs.
- **Owns:** `.github/workflows/ci.yml` (cache lines only; D3 touches the same file, so land D3 first or rebase).

### D5. Clippy and the two known warnings (S)
- **Add:** fix the two warnings `PITFALLS.md` records, in their own PR. Then make the `lint` job fail on clippy warnings for
  `terrane_core` (`-D warnings`).
- **Test:** `cargo clippy -p terrane_core --release --all-targets -- -D warnings` clean on Linux; confirm the count first.
- **Owns:** the two files with the warnings (find them with clippy), `ci.yml` (lint line).

### D6. Bench ledger with a regression check (M)
- **Problem:** `bench`, `parbench` and `regionbench` print numbers that are copied into docs by hand.
- **Add:** `tools/bench_check.sh`: runs `bench -- 7` and `parbench` three times, takes the median per line, compares to
  `docs/perf/baseline-<machine>.txt`, and prints the change. Flags more than 10 percent slower, and says the spread too
  (the note in `stability-next.md` says run-to-run noise was 0.3 s).
- **How:** plain text output, no JSON. Run on the PC and the Mac only; CI runners are too noisy for timing.
- **Test:** run once to make the baseline; run again to see "no change"; edit a baseline to see a flag.
- **Owns:** `tools/bench_check.sh`, `docs/perf/`. Reads the bench bins (owned by the engine threads).

### D7. Memory index helpers (S)
- **Problem:** threads spend tokens reading whole folders. `tools/memory_index.sh` lists but cannot scaffold or check.
- **Add:** three subcommands:
  - `new session <slug>` and `new decision <slug> <Status>` write the file with the required sections (Made, Verified,
    Not verified, Next; title and `Status:` line), dated today.
  - `next <keyword>` prints only the Next section of the newest matching session.
  - `check` fails when a changed `memory/decisions/*.md` lacks a `Status:` line or a session lacks a section.
- **How:** plain sh (grep, sed, awk, sort) so it runs on Mac, Linux and Git Bash. Run `check` in the docs-only CI path
  (add a job that runs only when `memory/` or `docs/` changed).
- **Test:** scaffold a file in a temp copy; break one; `check` must name the file.
- **Owns:** `tools/memory_index.sh`, `.github/workflows/ci.yml` (new small job; D3 and D4 touch the same file).

### D8. Worktree helper for threads on the PC (S)
- **Add:** `tools/new_worktree.ps1 <slug>`: fetches `origin/main`, runs `git worktree add C:\dev\orvale-<slug> -b <branch>
  origin/main`, and prints the next command. Refuses if `C:\dev\Orvale` is not on `main`.
- **Test:** run in a scratch clone; the second run with the same slug must refuse.
- **Owns:** `tools/new_worktree.ps1`.

### D9. PR template that mirrors the workflow (S)
- **Add:** `.github/pull_request_template.md` with the headings from `docs/WORKFLOW.md` section 4: What changed, Why, Checked
  (what you ran), Not checked (what you did not see running), Screenshots, Hand-back note, Logs added.
- **Constraint:** the project's attribution block must stay on top of the body (project rule). The template adds headings
  only, no credentials and no internal host names.
- **Owns:** `.github/pull_request_template.md`.

### D10. Launcher screenshot harness (L, optional, after D2)
- **Idea:** render the launcher in a headless window and save each sheet, so the look can be checked without the PC.
- **Why it is last:** eframe needs a window. Check first whether egui's headless or `egui_kittest` path is usable with the
  version pinned in `Cargo.lock`. Check crate versions before naming one.
- **Owns:** a new `crates/orvale_launcher/tests/` folder if it goes ahead.

### D11. Version tag on every merge to main (S)
- **Decided 5 Dec 2026:** Nate said yes to a version number on every merge to `main`, for the launcher news panel (L2).
- **Add:** a workflow on push to `main` that creates the next tag, `vMAJOR.MINOR.PATCH`, and pushes it. Start at `v0.1.0`
  at the current `main`. Bump PATCH by default; a PR label `minor` or `major` bumps the other part.
- **How:** the workflow reads the highest existing `v*` tag and adds one. It needs a token with permission to push tags,
  the same kind of secret `update-open-prs.yml` uses. Tags are never moved or deleted by the workflow. If a run fails,
  the next run takes the next free number, so a gap is possible and fine.
- **Test:** on a throwaway fork or a test tag prefix, merge a test PR and see one new tag. Then check the launcher's Versions
  list shows it.
- **Owns:** a new `.github/workflows/tag-merge.yml`. Default is to tag every merge, docs-only ones included, as Nate asked.
  If that makes the Versions list noisy, the devtools thread can propose skipping docs-only merges in a follow-up.

## Decided (5 Dec 2026, Nate)

1. **Version tags:** yes. Every merge to `main` gets a version number (D11). The launcher news panel (L2) shows them.
2. **Quality presets:** three (Low, Balanced, High). L3 is built for three.

## Order and dependencies

1. **Now, in parallel (no shared files):** D1, D5, D7, D9. These are small and unblock the rest.
2. **Next:** D3 and D4 together (both touch `ci.yml`, so one thread owns that file), then D2 (capture and contact sheet).
3. **Then:** L1, L5, L7, L8 (launcher only, no game files).
4. **After the game thread lands its settings preset and adapter file:** L3 and L6.
5. **After D2:** L9 (real carousel shots).
6. **Later:** L2 (after the tag policy), L4 (crash card), L10 (Mac parity), D6 (bench ledger, needs the PC), D8, D10.

Thread model: Haiku 5.5 high, the default, for every item here. Nothing in this plan needs Opus.

## Ownership (so two threads never edit one file)

| Thread (proposed) | Files it owns |
| --- | --- |
| Launcher | `crates/orvale_launcher/**`, `*.command`, `update_and_run.*` (D1 is the one exception, done first) |
| Devtools | `tools/**`, `.github/workflows/ci.yml`, `.github/workflows/tag-merge.yml` (D11), `.github/pull_request_template.md`, `docs/perf/`, `docs/engine/DIGESTS.txt` |
| Game (menus or systems) | `crates/orvale_shell/src/settings.rs`, `crates/orvale_game/**`, `crates/terrane_app/src/capture.rs` (read only here) |
| Engine (world) | `crates/terrane_core/src/bin/*` (bench bins) |

Shared, edit only in a small PR and say so: `crates/orvale_shell/src/settings.rs`, `ci.yml`, `PITFALLS.md`.

## Decisions I made (say if you want a different one)

1. The launcher keeps its current stone and block look. Glass style 1 is for the in-game menus, which are the subject of
   `menus-ui.md`. The launcher was already built to a different look, so changing it is a separate decision.
2. Quality presets (L3) reuse the numbers in `docs/engine/PERFORMANCE.md`. No new numbers are made up in the launcher.
3. Save backups (L5) never delete a save. Pruning only removes whole old backup folders.
4. Timing checks (D6) run on the PC and the Mac only, not in CI. Shared runners are too noisy.
5. Digest checks (D3) go in `core-tests`, which already runs on every PR.
6. The contact sheet (D2) uses the image crate `terrane_app` already has. No new dependency.

## Open questions

None for the launcher and tooling plan. Both questions raised on 5 Dec are answered in Decided above.

## What this plan does not cover

- Gameplay, menus, animation and world work: those are in `menus-ui.md`, `animation-characters.md`,
  `systems-mechanics.md` and `world-immersion.md`.
- Any change to the rendering code. The capture presets are read, not edited.
- Save file format. The save backup only copies files.

## Verified for this plan

- Read `docs/INDEX.md`, `docs/WORKFLOW.md`, `docs/plans/stability-next.md`, the launcher outline (function and type list),
  `ci.yml` job names and steps, `scripts/update_and_run.bat`, the bench bin list, and the `Settings` struct.
- Not read in full: `ui.rs` bodies, `process.rs` bodies, the capture preset list, `docs/engine/PERFORMANCE.md`. Item
  details that depend on them (exact function bodies, preset numbers, the digest runtime) are marked as checks to do in
  the owning thread before coding.
- Nothing compiled or run. This is a plan; no code changed.

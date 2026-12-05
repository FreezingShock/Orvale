# Session: codebase audit (4 Dec 2026)

Thread: "Audit the whole codebase" (Nate). Read from `origin/main` at `c9f59b6` (#259).

## Made

- `docs/audits/AUDIT_2026-12.md`: the audit. 20 findings, ranked (P1 to P3), with file and line for each, and an owner
  or "not fixed" status. Lists what was run, what was read, and what was not verified.
- Boundary: `terrane_core/src/command.rs` no longer names the game in its header comment, so it is removed from
  `KNOWN_BREAKS` in `terrane_core/tests/boundaries.rs` (27 entries down to 26).
- Lints: unused `id` binding in `orvale/src/mining.rs` (now `_`), unused `self` import in `orvale/src/ground.rs`.
- Docs drift, factual lines only:
  - `docs/REFERENCE.md`: eight runtime env vars added (`TERRANE_MEMORY_MB`, `TERRANE_CROSSFADE`,
    `TERRANE_ICON_SHEET`, `TERRANE_MORPH_FROM`, `TERRANE_MORPH_AT`, `ORVALE_THREADS`, `ORVALE_CHEATS`,
    `ORVALE_RELAUNCH`). The last two are marked as set by the launcher and not read by the game. Build rows
    now name `orvale_game` (the game binary is `terrane_app`). Clippy line now says two warnings.
  - `docs/WORKFLOW.md`, `REFERENCE.md`: the build line names `orvale_game`.
  - `CLAUDE.md` and `PITFALLS.md`: known-break count 67 to 121 uses in 25 files; the village module has moved,
    and `terrane_core` still holds the village's top block and salts; the menus are in `orvale_game`.
    The fixed points were not touched.
  - `docs/audits/AUDIT_2026-11.md`: status note at the top (not edited otherwise).

## Verified

- `cargo test --release -p terrane_core -p orvale` on the branch: exit 0, 458 passed, 0 failed.
- `cargo test --release -p terrane_core --test boundaries`: pass, with the shorter list.
- `cargo test --release -p terrane_app -p orvale_launcher -p orvale_game -p terrane_ui -p terrane_props` on the
  branch, after the code changes: 138 passed, 0 failed, 2 ignored.
- `cargo fmt --all -- --check`: clean on the branch.
- `cargo clippy` on `orvale` and `terrane_core`: the two `unused` warnings are gone.
- Linux container only (4 vCPU, `libasound2-dev` installed by apt).

## Not verified

- Nothing was run on Windows or macOS. Platform code was read, not run.
- The game was not started and nothing was looked at on a GPU. No screenshots.
- Save findings (region read error, silent save failure, edits not applied at LOD 1 and up) are read from code
  only. They are with the saves thread.
- The stone button hover colour (`crates/terrane_app/src/menu/widgets.rs:289-295`) is read from code. Not changed.

## Next

- Saves thread: findings 1 to 3 in the audit.
- Perf thread: findings 5, 7, 11, 20 (and the save rewrite cost).
- Nate: decide on the two no-op settings (`Allow cheats`, `Worker threads`), the boundary rule for game words
  (section 4.1), and whether CI should run tests on Windows and macOS (section 4.7).

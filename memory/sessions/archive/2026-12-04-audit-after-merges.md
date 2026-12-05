# Session: audit after the 4 Dec merges

Thread: "Audit code after today's merges" (coordinator relay, 22:30Z: audit main for problems today's merges introduced, fix real issues in small PRs, list findings by severity). Base `origin/main` at `7022992` (#289). Branch `claude/project-thread-i6h52m`. Report: `docs/audits/AUDIT_2026-12-merges.md`.

## Made

- `crates/terrane_core/tests/region_edits_in.rs`: five tests for `RegionStore::load_edits_in`, the saved half of the coarse-edit path from #283 (negative coordinates, region edges, exclusive upper bound, all three axes, empty and backwards boxes, cleared chunks, reopen after flush). No code changed; all pass.
- `docs/audits/AUDIT_2026-12-merges.md`: eight findings ranked by severity, what was checked and found fine, and hand-offs.

## Verified

- `cargo test --release -p terrane_core -p orvale` on `origin/main`: exit 0, every test binary passes.
- `cargo test --release -p terrane_core --test boundaries`: 2 pass.
- `cargo test --release -p terrane_core --test region_edits_in`: 5 pass.
- `cargo fmt --all -- --check`: clean.
- `cargo check --release -p orvale_game -p orvale_launcher --locked` (after `apt-get install libasound2-dev`): compiles, 0 warnings.
- `cargo clippy --release -p terrane_core -p orvale --all-targets`: 0 errors, 21 warning sites (2 in `terrane_core/anim.rs`, 19 in `orvale`, style only).
- Read, not run: `region.rs` read-failure handling (fixed, `unreadable` set), `save/codec.rs` indexing (equipment arrays sized to `Action::ALL`), `save/mod.rs` autosave gating, `par.rs` pool (catch_unwind per item, caller waits for every worker), drop merge ghosts, `breaking.rs` order of checks.

## Not verified

- Windows and macOS: not run here (CI).
- App crate tests (`terrane_app`): not run, compile only.
- GPU: no Vulkan driver in this container, so nothing rendered. Finding 2 (per-frame order write in `pool.rs`) is a code read only.
- Coarse overlay with saved edits and a populated in-memory edit set: not measured (Finding 1).

## Next

- After #76 merges: index in-memory edits by region in `world.rs` (Finding 1), and add saved-edit cases to `coarse_tests` (Finding 3).
- Render thread with PC check: skip the per-frame `write_order` when sorting is off (Finding 2). Write the identity order once per page.
- After #290 merges: the pool keeps idle threads and uses a `transmute` for the lifetime erase (Finding 6).
- A lint PR for the clippy style warnings (Finding 7).

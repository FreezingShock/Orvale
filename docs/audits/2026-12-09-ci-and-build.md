# CI and build audit (9 Dec 2026)

Scope: `.github/workflows/`, build profiles, dependency usage. No game code changed.

## Measured (this Linux container, 4 cores, 15 GB, cold target dir)

| Step | Wall time |
| --- | --- |
| `cargo test --release -p terrane_core --no-run` (no deps) | 22 s |
| `cargo build --release -p orvale_game -p orvale_launcher --locked` (cold) | 177 s |

Not measured yet: Windows and macOS timings (the CI runners and Nathan's PC). Nathan's PC run is to be queued through the coordinator, one game job at a time.

## What is slow, and why

1. **Queue churn, the main cause of cancelled and stuck PRs.** `update-open-prs.yml` runs on every push to `main` and merges `main` into every open auto-merge PR. Each merge starts a full `CI` run on each PR, including the macOS and Windows builds. On 9 Dec the queue held 27 runs, and #780 and #762 showed a stuck merge state. Cost grows as open PRs times pushes to main.
2. **Cache writes from every PR.** `Swatinem/rust-cache` saved a cache from every PR run, so PRs overwrote each other's caches. Fixed in this PR: only `main` saves (`save-if`), and PRs read main's cache.
3. **Windows and macOS build the whole workspace from cold on each PR** until the cache is warm. Expected to drop after fix 2, not yet measured.
4. **Tests are built twice per app job**: `cargo build --release` then `cargo test --release` for the same crates. The test binaries are separate artifacts. Could share by running only `cargo test --release --no-run` once, not yet changed.
5. **`lint` is `continue-on-error`**, so it costs runner time and reports nothing that blocks. Left as is; the lint owner decides.

## Done in this PR

- `ci.yml`: `save-if: ${{ github.ref == 'refs/heads/main' }}` on the four `rust-cache` steps (core-tests, app-windows, app-macos, lint).

## Recommended, needs Nathan

- **Merge queue** (the real fix for churn). Settings, Rules, Rulesets, `main` ruleset: turn on "Require merge queue", merge method Squash. `ci.yml` already has a `merge_group` trigger, so required checks run on the queued commit. Once the queue is on, `update-open-prs.yml` can be removed: the queue tests each PR against the latest `main` itself. Nathan turns this on; the coordinator asks him.

## Not changed, checked

- Dependencies: a grep of every declared dependency in each crate's `src/` shows each is used at least once. `cargo machete` and `cargo udeps` were not run (not installed here), so unused dev-dependencies are not fully verified.
- Dependency versions belong to the dependency-upgrades thread (glam, egui, wgpu). Not touched here.

## Unverified

- Effect of `save-if` on runner time: needs a few PR runs on GitHub to compare.
- Windows and macOS build times before and after: needs a CI log comparison.

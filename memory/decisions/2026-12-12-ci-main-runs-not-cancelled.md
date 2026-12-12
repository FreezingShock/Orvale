# Runs on main are not cancelled; core-tests is one cargo run

Status: Decided (my call, 12 Dec 2026, thread "Audit tests, scripts and CI speed"; Nate asked for the tests and CI audit)

## Decision
- `ci.yml` cancels an older run only for pull requests (`cancel-in-progress: ${{ github.event_name == 'pull_request' }}`).
  Pushes to main always run to the end.
- `core-tests` runs `cargo test --release -p terrane_core -p orvale_core --locked` as one step instead of two.

## Why
- Of the last 100 CI runs on main, 75 were cancelled by the next merge. `app-macos` only runs on main, so macOS was
  rarely checked at all, and a main run that changes `Cargo.lock` could be cancelled before it saved the cache.
- GitHub still drops older runs that are only queued behind a running one (it keeps the newest), so the queue does not
  grow without bound.
- Two cargo invocations compiled and linked the two crates' test binaries one after the other.

## Cost and revert
- More macOS and Windows minutes on main (one full run per merge instead of the last of a burst). Revert by setting
  `cancel-in-progress: true` again.
- No required check changed or weakened. Job names are the same.

# Session: CI and build audit (9 Dec 2026)

## Made
- `docs/audits/2026-12-09-ci-and-build.md`: audit and measured Linux build times.
- `ci.yml`: `save-if` on rust-cache so only main writes the cache.

## Verified (and how)
- `tools/quiet.sh` cold builds: terrane_core tests 22 s, game and launcher release 177 s (Linux, 4 cores).
- `ci.yml` parses as YAML (python yaml).
- Each declared crate dependency has at least one use in its `src/`.

## Not verified
- Windows and macOS timings; effect of save-if on CI time (needs GitHub runs).
- cargo machete/udeps not run.

## Next
- Nathan decides on the merge queue; if on, remove `update-open-prs.yml`.
- Queue one PC build timing through the coordinator.

## Later the same day (updates to the audit)

Merged: #788 (main-only Rust cache, audit page), #798 (self-hosted Windows runner option, one build step, lint on main,
macOS off PRs, BelowNormal priority and CARGO_BUILD_JOBS=12 on the PC), #804 (Git for Windows bash on PATH, PowerShell
for the priority and cargo steps), #796 (update-open-prs removed).

- update-open-prs.yml was disabled on the repo (`actions/workflows/update-open-prs.yml/disable`) to stop head churn while
  #796 ran. It is removed on main now. Re-enable is not needed.
- The first nate-pc app-windows runs failed at the priority step (pwsh missing), then at the toolchain step (bash missing).
  Fixed by #804. A green nate-pc run: build of binaries and test binaries 99 s, tests 40 s (676 pass, 1 ignored).
- #802 closed as superseded by #804.

Not verified: whether the priority message appeared in the PC log (the matched line may be script text). The BelowNormal
priority and the 12-job cap have not been measured against a playtest.

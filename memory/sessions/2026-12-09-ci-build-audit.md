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

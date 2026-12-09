---
name: runtime-version-docs-skip
description: Session 9 Dec 2026: version read at run time from target/release/version.txt; docs-only pulls skip the cargo build.
---
# Session: run-time version and docs-only skip (9 Dec 2026)

## Made
- `orvale_core::version` reads `version.txt` next to the running program; build-time values are the fallback.
- The launcher's update step writes `target/release/version.txt` (tag and short hash) after each pull, before the build
  decision.
- A pull whose changed paths are all `.md`, `docs/`, `memory/` or `tools/` skips `cargo build` and marks the new HEAD built.
- The stage label says "Only docs changed, so the game does not need a rebuild".

## Verified
- `cargo test -p orvale_core -- version docs_only`: 15 pass.
- `cargo build -p orvale_launcher -p orvale_game`: builds (Linux).
- Debug incremental proxy (this container, not the PC): docs-only commit then `cargo build -p orvale_game` took 3.2 s;
  a one-line game edit took 3.6 s. Release numbers are not measured here.

## Not verified
- The skip path end to end on a real update (not run here).
- Release build times, and the PC benchmark. Needs a slot on Nate's PC.

## Not done (next)
- Code changes still rebuild: `build.rs` reruns on every commit (`.git/logs/HEAD`) because the Updates history is compiled in
  from `updates.tsv`. Moving that to a run-time file is the next step for faster code updates.

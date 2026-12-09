---
name: runtime-history
description: Session 9 Dec 2026: update history read at run time from target/release/updates.tsv; build.rs no longer relinks on each commit.
---
# Session: run-time update history (9 Dec 2026)

## Made
- `history::bundled_text()` reads `updates.tsv` next to the program, else the build-time snapshot. The game's Updates page
  (`updates::bundled`) uses it.
- The launcher's update step writes `target/release/updates.tsv` after each pull, only when the checkout has full history
  and tags (the same test build.rs used).
- `build.rs` no longer watches `.git` refs or HEAD. The build-time history stays as the fallback.

## Verified
- `cargo build -p orvale_launcher -p orvale_game`, and `cargo test -p orvale_core -- version docs_only history updates`: pass.
- Bench (debug build, this container): after a git ref change with no code change, `cargo build -p orvale_game` took 0.19 s.
  Before, a docs-only commit rebuild took 3.2 s.

## Not verified
- Release timings, and a real update on the PC. A real run must confirm the history shows the new commits.

## Next
- PC run covering the modals, the game page, and a real update with release timings.

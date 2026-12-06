# Session: show the tagged version in game

## Made
- `crates/orvale_core/build.rs` reads the newest `v*` tag with `git describe` into `ORVALE_TAG_VERSION`.
- `crates/orvale_core/src/version.rs`: `release()` returns the tag version, or `Cargo.toml` when there is none. The label uses it. `VERSION` stays the milestone, so the changelog test still holds.
- `docs/workflow/version-tags.md`: what the game shows now.
- Fixed the first tag run (#384): the runner had no git identity.

## Verified (and how)
- `cargo test --release -p orvale_core --lib`: 338 passed.
- Build output on a checkout with tags: `ORVALE_TAG_VERSION=0.1.1`.
- `cargo fmt --all` clean.
- Tag `v0.1.1` exists on origin (commit 28c1585, from #384's merge).

## Not verified
- Not run on the GPU or seen in the title screen. The label change is text only.
- Windows and Mac builds not compiled here (orvale_core has no platform code).
- The Versions cards still end at 0.1.0, so the newest card is older than the label.

## Next
- Decide whether each tag should get a changelog card, or keep cards for milestones only.

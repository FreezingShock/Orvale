# Version tags on main

Every merge to `main` gets a version tag. `.github/workflows/tag-main.yml` makes it, so nobody tags by hand.

## The scheme

- Each push to `main` tags its commit with the next **patch** version: `v0.1.1`, `v0.1.2`, and so on.
- A commit subject with `[minor]` bumps the minor part and resets patch (`v0.2.0`). A subject with `[major]` bumps
  the major part (`v1.0.0`). Squash merges use the PR title as the subject, so put the marker in the PR title.
- The first run has no tag yet, so it starts from the version in `crates/orvale_core/Cargo.toml` (`0.1.0`). Its first
  tag is therefore `v0.1.1`.
- Tags are annotated, and each one names the commit subject it came from.
- Runs queue (`concurrency: tag-main`), so two quick merges get two different tags.
- A commit that already has a version tag is skipped. A tag that exists on another commit fails the run; fix it by hand.

## What the game shows

The title screen and launcher label (`v0.1.1 · 3f2a9c1`) use the newest version tag reachable from the build
(`crates/orvale_core/build.rs` reads it with `git describe`). A build without tags, such as CI's shallow checkout,
falls back to the milestone version in `crates/orvale_core/Cargo.toml`.

The Versions cards still come from `crates/orvale_core/data/changelog.txt`, one card per milestone. They are not
written for every tag, so the newest card can be older than the label. Its version must match `Cargo.toml`, which
a test enforces. Bump `Cargo.toml` and add a card by hand at a milestone, as before.

## Checking it

- Tags: `git fetch --tags && git tag -l 'v*' | sort -V | tail -3`
- The run: the Actions tab, workflow "Tag main". A failed run has a message that names the problem.

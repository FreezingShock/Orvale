# Version tags on main

Releases are batched: one release per about 25 merged changes (Nate, 13 Dec 2026; this replaces "tag every merge").
`.github/workflows/tag-main.yml` makes them, so nobody tags by hand.

## The scheme

- Every push to `main` counts the changes since the newest version tag (`git rev-list --first-parent --count`, one
  per squash merge). At **25 or more** the run tags that commit and publishes a GitHub release whose notes list the
  merged changes. Below 25 it does nothing.
- Change the threshold with the repo variable `RELEASE_EVERY` (Settings > Variables), no code change needed.
- **Cut one early:** Actions > "Tag main" > Run workflow. It releases at once if there is at least one change since
  the last tag.
- Bump: `[minor]` or `[major]` in any PR title since the last tag raises the bump (highest wins); otherwise patch
  (`v0.1.4` to `v0.1.5`). After `.9` the minor rolls over: `v0.28.9` is followed by `v0.29.0`. Put the marker in the PR title; squash merges use it as the subject.
- Tags are annotated. A commit that already has a version tag is skipped. A tag that exists on another commit fails
  the run; fix it by hand.
- Runs queue (`concurrency: tag-main`).

## Updates between releases

The launcher updates from `origin/main` commits (`crates/orvale_launcher/src/process.rs`), not from tags, so players
and Nate get every merge whether or not a release was cut. Between releases the build label shows the last tag plus
the commit hash (`v0.1.4 · 3f2a9c1`).

## What the game shows

The title screen and launcher label (`v0.1.1 · 3f2a9c1`) use the newest version tag reachable from the build
(`crates/orvale_shell/build.rs` reads it with `git describe`). A build without tags, such as CI's shallow checkout,
falls back to the milestone version in `crates/orvale_shell/Cargo.toml`.

The Versions cards still come from `crates/orvale_shell/data/changelog.txt`, one card per milestone. They are not
written for every tag, so the newest card can be older than the label. Its version must match `Cargo.toml`, which
a test enforces. Bump `Cargo.toml` and add a card by hand at a milestone, as before.

## Checking it

- Tags: `git fetch --tags && git tag -l 'v*' | sort -V | tail -3`
- The run: the Actions tab, workflow "Tag main". A failed run has a message that names the problem.

## GitHub releases

Each automatic tag also publishes a GitHub release titled `Orvale vX.Y.Z · <Name>`. The name comes from the update
log's rotation (`THEMES` in `crates/orvale_shell/src/updates.rs`); the workflow repeats the list, so change both
together. The notes hold the name, its update-log colour and one line per merged change.

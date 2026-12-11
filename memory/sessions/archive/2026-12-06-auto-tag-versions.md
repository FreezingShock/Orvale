# Session: auto-tag versions on merge

## Made
- `.github/workflows/tag-main.yml`: on each push to main, tags the commit with the next patch version. `[minor]` and
  `[major]` in the subject bump higher. Skips commits already tagged. Fails if the computed tag exists on another commit.
- `docs/workflow/version-tags.md`: the scheme and what it does not change.
- `memory/decisions/2026-12-06-version-tag-every-merge.md`.

## Verified (and how)
- YAML parses (python yaml safe_load; one job, `tag`).
- Bump arithmetic checked in a shell snippet: patch, minor and major cases give v0.1.1, v0.2.0, v1.0.0 from 0.1.0.
- Not run on GitHub yet.

## Not verified
- The workflow has not run. Whether a tag-protection ruleset blocks `GITHUB_TOKEN` from pushing tags is unknown.
- actionlint not available in the cloud session.
- Repo had no git tags before this change, so the first tag will be v0.1.1.

## Next
- Decide whether the game's version (Cargo.toml, title screen) should read the latest git tag. Currently it does not,
  so the tag and the in-game version can differ.
- Check the first tag run on the Actions tab.

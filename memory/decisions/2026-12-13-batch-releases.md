# Batch releases: one tag per about 25 merges
Status: accepted (Nate, 13 Dec 2026). Supersedes the 5 Dec "tag every merge" rule (#383/#384).
Why: a patch tag per commit buried real releases. Now `tag-main.yml` tags and publishes a GitHub release only when
25+ changes built up since the last tag (variable `RELEASE_EVERY`), or on manual dispatch. Updater is unaffected: it
follows origin/main commits. Details: docs/workflow/version-tags.md.

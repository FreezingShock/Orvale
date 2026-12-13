# Batch releases
## Made
- tag-main.yml counts first-parent commits since the last tag; releases at 25+ with notes listing the changes; manual dispatch cuts early; `RELEASE_EVERY` overrides.
- docs/workflow/version-tags.md and decision file updated.
## Verified (and how)
- Workflow YAML parses. Checked the launcher reads origin/main commits, not tags (process.rs).
## Not verified
- The workflow has not run on GitHub. First push to main after merge will likely cut a release at once (many untagged commits since v0.1.x).
## Next
- Watch the first run in Actions; set `RELEASE_EVERY` if 25 is wrong.

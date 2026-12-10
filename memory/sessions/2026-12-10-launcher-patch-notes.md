# Session: launcher patch notes feed

## Made
- `orvale_core::patch_notes` (tests), launcher fetches PR bodies with the feed, Latest card and Update log use player lines, `## Player notes` convention in WORKFLOW.md, snapshot script, kb note.

## Verified (and how)
- `cargo test --release -p orvale_core -p orvale_launcher --locked` pass; drift check clean; launcher built and captured under Xvfb (software GL) with the real feed: /mnt/project-files/launcher-patch-notes/.

## Not verified
- Windows and Mac builds (CI decides); the game build needs ALSA, not installed here. Not run on a real GPU or on the PC.
- Real PR bodies have no Player notes yet, so today's lines are tidied titles.

## Next
- Game Updates screen could use `patch_notes::lines`. Remind threads to write Player notes. Regenerate data/notes.tsv with scripts/write_updates.sh when releasing.

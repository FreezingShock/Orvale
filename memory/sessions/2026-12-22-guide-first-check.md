# First check of the one guide (22 Dec 2026)

## Made
- Moved the two launcher capture lines from `docs/pitfalls/captures.md` (12 bytes under its limit) to `launcher.md`.

## Verified (and how)
- `sh tools/check_drift.sh --strict`.
- One code thread started after the guide merged: from its transcript, it read `items-and-recipes.md` and its design
  docs, not `INDEX.md`, `WORKFLOW.md` or `PITFALLS.md`, and added a lesson with `lesson.sh`.
- Session logs merged since carry concrete Lessons.

## Not verified
- More than one new thread.

## Next
- `menus.md`, `input-scripts.md` and `worldgen.md` are over 8,000 of 9,000 bytes; whoever hits the limit folds or splits.

## Lessons
- none: moving two lines.

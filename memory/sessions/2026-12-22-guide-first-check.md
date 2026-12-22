# First check of the one guide (22 Dec 2026)

## Made
- Moved two launcher lines from `captures.md` to `launcher.md`.
- Condensed `menus`, `input-scripts`, `worldgen` and `captures` from about 8,300 bytes each to 2,500 to 3,200:
  merged overlaps, dropped lines a test or a code fix now covers.
- `tools/lesson.sh`: past 8,000 bytes it asks for a merge or `REPLACE="<old title>"` instead of adding.

## Verified (and how)
- `sh tools/check_drift.sh --strict`.
- `lesson.sh` refused an add past 8,000, accepted it with `REPLACE`, and refused a `REPLACE` that matched nothing.
- One code thread started after the guide merged: from its transcript, it read `items-and-recipes.md` and its design
  docs, not `INDEX.md`, `WORKFLOW.md` or `PITFALLS.md`, and added a lesson with `lesson.sh`.
- Session logs merged since carry concrete Lessons.

## Not verified
- More than one new thread.

## Next
- Watch whether threads replace lines well or just shorten them badly.

## Lessons
- none: the change is to the lesson files themselves.

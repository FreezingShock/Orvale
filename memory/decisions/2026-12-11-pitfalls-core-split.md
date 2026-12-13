# PITFALLS.md is a short always-read core; lessons go to area files

Status: Decided (11 Dec 2026, full audit phase 5a; Nate approved the audit plan, decision D2)

`PITFALLS.md` holds only rules for every change (Code, Repo and parallel threads), about 6 KB. `tools/lesson.sh` never
writes it: `repo` and `code` lessons go to `docs/pitfalls/prs-and-ci.md`, `ui` lessons to `docs/pitfalls/menus-and-input.md`,
the rest to their area files as before. A rule moves into the core only by hand, when it was broken in two PRs (retro
question 4), and it replaces the area lines it came from.

Why: `lesson.sh` sent every `code` and `repo` lesson to `PITFALLS.md`, which grew to 35.8 KB, 80 of 168 lines under
"Added by retrospective", with the rustfmt lesson written seven times. Every thread paid for it at start.

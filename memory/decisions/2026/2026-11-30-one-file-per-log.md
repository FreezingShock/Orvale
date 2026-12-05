# Session logs and decisions: one file each

Status: Decided

Session logs go in `memory/sessions/<YYYY-MM-DD>-<slug>.md`, and decisions in `memory/decisions/<YYYY-MM-DD>-<slug>.md`. The shared `memory/archive/SESSION_LOG.md` and `memory/archive/DECISIONS.md` are frozen history and are not appended to.

**Why:** the shared logs were appended by every thread, so PRs kept going dirty (#16, #17, #22). `merge=union` in `.gitattributes` did not stop it on github.com.

**How to apply:** read every file in `memory/decisions/` and the newest file in `memory/sessions/`. Add your own file in the same PR. Rules are in `docs/WORKFLOW.md` and `CLAUDE.md`.

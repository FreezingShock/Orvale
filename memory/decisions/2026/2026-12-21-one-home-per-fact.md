# One home per fact, and checks that keep the docs current

Status: Decided

Asked for by Nathan on 21 Dec 2026: audit, organize, condense and centralize the docs and memory, and make them keep
themselves current.

- Each kind of fact has one home, listed in the table in `docs/INDEX.md`. Link to it, do not copy it.
- Each `docs/` folder has a `README.md` or `INDEX.md` that lists all its files.
- Start files and pitfall files have size budgets. Over budget means condense, not raise the number.
- `tools/check_drift.sh` (run by CI) enforces both, and rejects committed saves, map dumps and caches.
- The code map is generated from `//!` headers by `tools/module_map.sh`, so it cannot go stale.
- A mistake that gets past the loop twice changes the check, not only the text (`docs/workflow/retro.md`).

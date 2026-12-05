# Thread startup reads four files, and area files only when the area row names them

Status: Decided
Date: 5 Dec 2026

**Context.** Every thread read CLAUDE.md, the whole PITFALLS.md, the whole WORKFLOW.md and the knowledge-base index before
its first change: about 52 KB of docs, before any decision or code. Nathan is short of usage, and a thread that reads
docs it does not need starts slower and less focused.

**Decision.** The always-read set is four files, about 31 KB: `CLAUDE.md`, `docs/INDEX.md` (the area rows), `PITFALLS.md`
(its index, Code, and Repo and parallel threads) and `docs/WORKFLOW.md`. A thread reads the files named in its area row
of `docs/INDEX.md`, and nothing else until it needs it. Area pitfalls live in `docs/pitfalls/<area>.md`. Session logs older
than two days go to `memory/sessions/archive/`, and `tools/memory_index.sh sessions` searches both. Parallel threads work
in named lanes (`docs/WORKFLOW.md`, section 8), so two threads rarely edit the same files.

**Applies to:** every thread. Written into `docs/INDEX.md`, `PITFALLS.md`, `docs/WORKFLOW.md` (sections 1, 6 and 8) and
`CLAUDE.md`, step 2 to 5.

**Not changed:** the merge rule (ready PR, squash auto-merge on), the PC rule (`C:\dev\Orvale` stays on `main`), the
boundary guard and every fixed point in `CLAUDE.md`.

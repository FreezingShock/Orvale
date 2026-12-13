# Launcher patch notes are player lines from PR bodies and titles
Status: accepted

Nathan asked for a patch notes feed in the launcher (10 Dec 2026). The feed already existed as raw commit titles. Decision:
each merge shows as a player-language line: the PR body's `## Player notes` bullets when present, else the PR title tidied
(`orvale_core::patch_notes::plain`: verb to past tense, no PR numbers, measurements and code quoting dropped, full stop).
Engineering titles (clippy, digests, `::` paths, tooling) are hidden. No LLM at build time, so it is deterministic and works offline
from the cache plus the committed `data/notes.tsv` snapshot. The game's Updates screen can adopt `patch_notes::lines` later.

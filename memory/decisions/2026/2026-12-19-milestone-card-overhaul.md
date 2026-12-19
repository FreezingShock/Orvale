# Milestone card overhaul: auto-leave, replace, reverse exit, builder

Status: Decided (19 Dec 2026, Nate asked for a nicer, more satisfying shared card). Seen only on a software GPU.

## Decision
- No click to dismiss. The card leaves by itself after `hold_for(rows)` (4.2 s + 0.7 s per row, max 8 s). A left click is not taken.
- A newer card replaces the one showing (old folds in 0.30 s). Only the newest waits.
- Exit is the entrance reversed (inside fades, plate folds to the line, line draws in, 0.55 s).
- Tier track of diamonds replaces the pip bars; a "Next milestone at N" line for collections.
- Any mechanic builds a card with `Unlock::custom` and the `with_*` row builders; colours come from one `pal` module.

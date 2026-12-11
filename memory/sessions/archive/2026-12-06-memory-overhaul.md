# Session: overhaul project memory and repo docs (6 Dec 2026)

## Made
- Project memory (/channel_private/): MEMORY.md rewritten as an index. New topic files: rules.md, game-design.md, game-world-items.md, ui-design.md, rendering-perf.md, open-questions.md. Kept: skill-areas-plan, nate-design-direction-2026-12-05, project_grass_density, biome-checklist, logo-placement. Marked superseded: stat-gear-loop (description), seasons (spawn line).
- Repo: docs/kb/MODULE_MAP.md (new) with crate, key files and entry points per area. docs/workflow/lanes.md (lane table moved out of WORKFLOW). docs/workflow/up-to-date-rule.md (section 9 detail moved out of WORKFLOW).
- Repo: stale crate name `orvale` changed to `orvale_core` in INDEX, kb/INDEX, WORKFLOW, PITFALLS, REFERENCE. Boundary count fixed (36 files in KNOWN_BREAKS, was 27).
- ROADMAP-next-week: #325, #343, #334 marked merged (checked on GitHub).
- Startup read (CLAUDE.md, INDEX, PITFALLS, WORKFLOW): 30.9 KB before, 29.0 KB after (wc -c, 6 Dec).

## Verified (and how)
- Crate names from Cargo.toml; module files from directory listings; KNOWN_BREAKS count by grep on boundaries.rs; PR states #325, #334, #343 via gh api (closed, merged).
- Doc paths in INDEX area rows exist (checked by script).

## Not verified
- Owning-plan column in MODULE_MAP is a name match, not checked against each plan's Owned files.
- Entry points are module lists and main functions, not a read of each file.
- The kb subsystem files were not re-checked line by line against code.
- Project memory "pause" and music default conflicts are listed in open-questions.md for Nate.

## Next
- Re-check the kb subsystem files against code (one area per thread).
- Watch the next 2 to 3 threads for missing files named in area rows.
- Nate to confirm: pause status, music default, long-run placement, Haiku thread model.

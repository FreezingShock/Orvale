# 2026-11-30: audit of engine, renderer and workflow (thread "Audit engine and workflow for speedups")

## Made
- `docs/audits/AUDIT_2026-11.md`: ranked findings (top 10 with impact, effort and owner area), gaps in the stack,
  workflow and memory notes, and eight proposed threads with the files each one owns and what blocks it.
- `docs/engine/PERFORMANCE.md`: a status block at the top. Items 2, 4 (mostly), 5 (part 1), 6 (cap) and 7 (seams)
  are done on main; the body is kept as history.
- `PITFALLS.md`: three entries (stale `origin/main`; the view is 14 by 6 by 14; edits past the finest ring, marked
  as unseen in game).
- `memory/README.md`: index of the memory folder (live, frozen, duplicate).

## Verified
- `cargo test --release -p terrane_core`: all pass, on `origin/main` 5d84734.
- `cargo run --release -p terrane_core --bin bench -- 7` (4-vCPU Linux container, one run):
  generate 2,744 chunks in 1.40 s (1,963 per s); mesh with the world 2.94 s (933 per s); 907,477 quads;
  83.08 MiB of vertices at 96 bytes per quad; 74,331 water quads.
- `cargo fmt --all -- --check`: clean.
- Chunk selection count from a Python replica of `lod::select` at spawn: 2,744 chunks; 1,176 at level 0 (14 by 6 by 14).
- Frustum estimate (Python, one pose, 60 degree vertical, 16:9, 3 by 3 by 3 samples per chunk): about 21 percent of
  drawn chunks in view.

## Not verified
- Nothing run on the PC or a GPU. No frame times, no look check, no capture presets.
- Findings 5 (edits past the ring) and 6 (a failed save drops the dirty flag) come from reading code only.
- Finding 8 (shadow redraw cadence) is arithmetic; its GPU cost is not measured.
- Clippy not re-run. The 23 warnings are from PITFALLS.md.

## Next
- Nathan: decide on `PROJECT_INSTRUCTIONS.md` vs `CLAUDE.md`, on removing `backups/app_v1/`, and whether to edit `ci.yml` for a deterministic bench gate.
- Main.rs split (already approved) is the first thread to start once the current batch is merged.
- Measurement thread (span timer and CI counts) can start now.

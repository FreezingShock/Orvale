# Session: per-edge fringe sources and black-edge fix

## Made
- Per-edge sources and tints for connected ground (#945), then a fix for black V-grass edges with per-edge tints (#963).
- Decision: memory/decisions/2026-12-10-fringe-per-edge-source.md.

## Verified
- Core tests (283) and app tests (302, naga validates the shader) pass.
- PC check of #963 (coordinator): spawn_top near-black pixels 285 on main, 0 on #963; bench spawn p50 4.88/4.94/5.00 ms (main/#963/off), same triangles.

## Not verified
- The village-spot screenshot on a fresh GPU run beyond the spawn check.

## Next
- Keep the PC bench on main for connected ground. Re-check any village edge that still shows a hard line.

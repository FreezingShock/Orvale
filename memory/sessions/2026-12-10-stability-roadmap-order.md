# Stability-first roadmap order (10 Dec 2026)

## Made
- docs/game/PRIORITIES.md: Nate's order, the performance rule, the stable gate table (fast flight, teleport, walk far,
  seed switch, leaves at distance, map feed, frame time), and a ranked list of 14 known render and streaming bugs.
- Pointers: CLAUDE.md (order of work), docs/WORKFLOW.md section 1, docs/game/ROADMAP.md (marked superseded where it differs).
- Decision file: memory/decisions/2026-12-10-stability-first-order.md.

## Verified (and how)
- Read docs/game/ROADMAP.md, docs/WORKFLOW.md, docs/STABILITY_LEDGER.md, docs/audits/AUDIT_RENDER_2026-12-08.md and the
  stream input scripts. Every script named in the gate table exists in docs/workflow/input-scripts/.
- Open PRs and issues checked on GitHub (10 Dec): five open PRs, no open issues.

## Not verified
- Nothing was built or run. This is docs only; no GPU or headless run.
- The gate thresholds (1 s map feed, 5% frame-time band) are proposals, not measured.
- Whether the listed "fixed" items hold on the PC: most fixes are unseen on a GPU.

## Next
- Nate confirms the gate thresholds and the gate seed.
- Coordinator starts fix threads from the ranked list. Top: fast-flight GPU run, coarse canopy check, map-feed lag source.
- Build a hole counter for the gate (sky-colour pixels under known ground) so "zero holes" is measured, not judged by eye.

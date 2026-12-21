# Garden build workflow: site cameras, building audits, the Brief (21 Dec 2026)

## Brief
n/a (tooling and docs; no building changed except the Study roof undersides).

## Made
- `tools/snap_site.sh <kind>`: front/left/right/back approaches, an inside view and a look-up view per Garden site. The ignored test `site_views` (garden_layout/audit_buildings.rs) picks each eye in open air with a clear sight line (no tree, building or terrain in the way); sites with no clear approach print as skipped. Writes a contact sheet when PIL exists.
- `garden_layout/audit_buildings.rs` (own file, `audit.rs` untouched): tests for BUILDING.md mistakes 1/2 (roof undersides exist, opposite-facing twin), 4 (plants on full blocks), 5 (ceilings in top slabs), 6 (clutter max 4), 7 (doors not buried in trees), 8 (sites do not overlap). Known offenders sit in each test's `KNOWN` list.
- The audit found the Study's roof undersides facing the same way as the stair above (a sawtooth ceiling, mistake 2); its own unit test had the wrong answer baked in. Fixed `study.rs::stair_under` and that test.
- BUILDING.md section 0 (the Brief), workflow step 0, snap_site.sh in step 3, section 11. New `docs/workflow/session-log.md` template with the Brief block.

## Verified (and how)
- `cargo test --release -p orvale_core garden`: 100 passed, 7 ignored.
- `OUT=/mnt/project-files/snap-site tools/snap_site.sh weaver`: six views, sheet_weaver.png; four exterior views clear, no camera in a tree.

## Not verified
- Other sites were not run through snap_site.sh. The Study roof fix was not seen in a capture (test only).
- The inside view picks the first open cell near the centre and can face a bed or loom (Weaver shot was blocked by a bed); the up view is fine.
- Clutter KNOWN: barns (2), cookhouse, grower home have 5-6 barrels/troughs/crates.
- Mistakes 3, 9, 10, 11, 12 still need eyes.

## Next
- Fix 3 (shared kit/gable) and fix 4 (declarative facing) are other threads; tests here should keep passing for them.
- Trim clutter at the four KNOWN sites; run snap_site.sh on every site and view the sheets.

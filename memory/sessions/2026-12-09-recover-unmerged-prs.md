# Session: recover work from closed unmerged PRs (9 Dec 2026)

## Made
- Checked the 15 closed-unmerged PRs (802, 797, 790, 759, 747, 744, 729, 709, 682, 617, 528, 520, 500, 250, 76) against main by matching added lines.
- Folded or superseded, no re-land: 802, 797, 790, 759, 747 (map), 744, 729, 682 (village), 528, 500, 250 (Mac updater; scripts/ on main has the fallback), 617 (pure move, obsolete).
- 709 (stairs retro): the lessons were already on main. The stairs code it carried is superseded by #757 and #809, so re-landing it would regress stairs. Nothing re-landed.
- 520 re-landed as #826 (merged): minimal rewrite behind TERRANE_BLOCK_ART_FAST=1. Bit 26, because bit 25 is BLEND_ON on main. A naga test validates the block shader.
- 76 re-landed in part as #827 (merged): gen.rs exact near-sea low behind TERRANE_FINE_WATER=1, default off. The toggle is in the gen-cache key.
- Launcher: both update scripts run `git pull --ff-only` on every start. They rebuild only when HEAD changed or a source is newer. Not timed on the PC.

## Verified (and how)
- coarse_cells_hide_no_fine_water fails on main and passes with TERRANE_FINE_WATER=1 (cargo test, cloud).
- Full terrane_core suite passes with the toggle off (277 passed).
- block_art tests pass, including the naga parse and validate of shader.wgsl (with the atmosphere header).
- Cloud bench for fine water: off 1264 ms, on 3009 ms for 404 cell groups, one run, seed 7. Off costs nothing.

## Not verified
- Block-art pixel equality and frame time: GPU only. Not benched here.
- Fine-water in-game look and load time on the PC.
- The launcher pull timing on the PC.

## Next
- Queued with "Run pending GPU checks on the PC": PC checks for #826 (toggle off vs on, captures and timings) and #827 (fine water toggle off vs on, coarse view near the sea, load time).
- Open work, parked: the world.rs open-face water seam change and water_seams.rs from #76. It changes meshes without a toggle and conflicts with the current padded(), so it needs its own rewrite behind a toggle.
- Nate to delete stale branches by hand: claude/self-hosted-powershell, claude/ci-merge-steps, claude/map-summary-edges, claude/map-audit, claude/map-render-cache, claude/village-leaves, claude/village-clean-plaza, claude/village-paths, claude/stairs-retro-179677460230824, claude/polish-tooltip-painters, claude/map-anim, claude/block-art-fast-cells, claude/world-map-views-1796634557, claude/project-thread-1h02v3, claude/project-thread-mkgtt7. Also claude/block-art-voronoi-fast and claude/fine-water-toggle now that both are merged.

## Retro (docs/workflow/retro.md)
1. Looked up: where the PR-diff check lives. The line-matching method is not written down anywhere; worth a note in docs/WORKFLOW.md later.
2. Went wrong: a cherry-pick of an old branch conflicted because the branch carried unmerged older commits. The fix was a minimal rewrite. Lesson: re-land from main, not from a stale branch.
3. Second copy: none.
4. Rule said twice: none.
5. Decisions: no rule changed.

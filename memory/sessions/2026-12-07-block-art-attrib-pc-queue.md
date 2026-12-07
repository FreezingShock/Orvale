# Session: block art per-group cost, PC queue note (7 Dec 2026)

## Made
- Note for the PC GPU-check queue. The Mac rerun is paused: Nathan is not at his Mac. No code changed.
- Context: #517 (audit) and #518 (Mac M2 numbers) merged; #520 (pruned Voronoi toggle) closed unmerged: identical
  pixels, no speedup (31.3 vs 30.7 ms village, 32.8 vs 31.7 ms plaza).
- Mac M2 numbers at 8c582b7: art on adds about 5 ms at village_windows and 8 ms at stand_plaza. Approximate: the
  frame log never settled (the world message stream never reaches 0).

## Verified (and how)
- Earlier Mac run: three runs per mode, medians of TERRANE_GPU_TIME lines (see the audit, docs/audits/AUDIT_BLOCK_ART_2026-12-07.md).
- Per-group split on the Mac was too noisy to name a group (stalls of 130 to 311 per run). Only the all-patterns-off control is consistent: about 27 ms village, 22.5 ms plaza.

## Not verified
- Which pattern group costs most. Still open.

## Next: PC GPU-check queue (commands for a quiet PC)
1. Worktree off origin/main (never on C:\dev\Orvale). Do not commit the edits below.
2. Temporary shader edits in `crates/terrane_app/src/shader.wgsl` only, one variant per build, reverted with `git checkout -- crates/terrane_app/src/shader.wgsl` afterwards.
   - V0: no edit (art on baseline).
   - V1: skip the Voronoi kinds: in `pattern` return the mean for kinds 6, 7, 9, 22.
   - V2: skip the turf and rock family: return the mean for kinds 1, 2, 3, 4, 5 (P_TURF to P_UNDER_SOIL and P_ROCK). Kind 23 (plaster) is not in this group.
   - V3: control, skip every pattern (`art_on()` returns false, or `surface` returns `mean` at its first line).
3. Per variant, per preset (`village_windows` and `stand_plaza`), three runs each:
   `TERRANE_GPU_TIME=1 TERRANE_CAPTURE=preset:<name>` (see docs/REFERENCE.md for capture variables). Take the median of the `gpu ms` lines per run, then the median of the three runs.
   Copy the PNG after each run; the next run overwrites it.
4. Run one job at a time, headless only, no keystrokes. Stop if the PC is in use.
5. Report a table: variant, preset, the three run medians, and the max. Note that the settled frame log cannot be used for this comparison (the world message stream never reaches 0), so the numbers are GPU time only.
6. Quiet PC only: close other apps first. Stall spikes on the Mac looked like display or compositor contention, so an unquiet machine gives noise.

## Next (after the numbers)
- Choose the cheapest pattern group that dominates, and open a PR for a pixel-identical change behind a toggle, if there is one.

# 2026-12-13 GPU look pass job

## Made
- `scripts/gpu_look_pass.ps1`: one batched PC job (22 presets, a block-gallery launch, 7 input scripts), output `target\pc-out\look-pass\<sha7>\`.
- `docs/workflow/input-scripts/look_pass_talismans.input`: all sigils and crests into the Talismans pouch, with tooltips.
- `docs/workflow/gpu-look-pass.md`: what it covers and what waits for merges.

## Verified
- Preset and item names checked against capture.rs and the item tables by grep. Nothing run: the app does not build in this container and PowerShell is not installed, so the .ps1 was not even parsed.

## Not verified
- The talismans script's coordinates (copied from talisman_pouch.input; shift-click of 9 hotbar cells). Whether `+night` is the right modifier for mob_fox/mob_levels (docs say `+h=22` generally).
- Banners (#1298), sugarcane (#1297), dye bottles (#1294) are open PRs, so not in this job.

## Next
- Coordinator runs it on the PC queue; read report.md, then fix what looks off in small PRs.

# 2026-12-13 Feathered ground-blend edge

## Made
- Shader `fringe_over`: coverage rule replaced by a wandering front (value noise along the edge) plus grain. No loose specks, no straight strip.
- Notes in docs/engine/GROUND_BLEND.md.

## Verified (and how)
- Built the game headless and captured `blend_audit` before and after on lavapipe; row F top shows clumped edges, no stray dots (/mnt/project-files/blend-dirt/).

## Not verified
- Not seen on a real GPU. Wrong-side dirt pixels from Nate's screenshot not reproduced. No perf bench (shader-only, few ALU ops only in fringe texels).
- Main had a duplicate `const CLOTH` in item_look.rs when I started (patched locally only, not in this PR).

## Next
- PC GPU look at dirt against stone; tune `front` (1.6 + 3.0) and grain (1.5) if too wide.

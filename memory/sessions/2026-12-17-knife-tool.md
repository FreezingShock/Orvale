# 2026-12-17 Knives are tools, CONSUMABLE narrowed

## Made
- `kind::is_tool_item` (knives, shears, bucket, water bucket, fishing rod): kind TOOL, one to a slot (`inventory::stack_limit`, used by the bag, slot moves, containers and save load).
- Arrows read AMMO. CONSUMABLE is now only seeds, saplings, fertilizer, bone meal and XP bottles; every other resource reads MATERIAL again (leather, paper, bone, pearl...).
- Preset `hud_tip_knife`.

## Verified
- orvale_core tests, boundary guard, release build, lavapipe capture (/mnt/project-files/material-tag/knife_tool.png).

## Not verified
- Real GPU; Mac. Existing saves with stacked knives are clamped to 1 on load (extra knives are lost; saves do not matter, Nate 8 Dec).

## Next
- Nothing open.

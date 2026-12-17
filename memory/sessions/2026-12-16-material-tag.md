# 2026-12-16 MATERIAL tooltip label

## Made
- `recipe::is_ingredient(key)` (derived once from crafting recipes, SMELTS, ALLOYS, TOP_ALLOYS; ANY_LOG expands to every log) and `kind::is_ingredient(stack)`.
- Header pills (`hud_tip.rs`): an ingredient gets a yellow (chat Yellow FF FF 55) MATERIAL pill after its kind pill; if its kind is already MATERIAL, that pill turns yellow instead. Width and set pill position follow.
- Presets `hud_tip_material` (log) and `hud_tip_material_dust`.

## Verified
- `cargo test -p orvale_core kind` passes; release build of orvale_game; headless lavapipe captures in /mnt/project-files/material-tag/.

## Not verified
- Real GPU look; Mac. Anvil and enchanting have no recipe table, so they are not counted. Pill fill reads olive-yellow (pill darkens its base).

## Next
- Retune pill fill if Nate wants it brighter; add anvil/enchant inputs if tables appear.

## 17 Dec follow-up
- Barley Seeds showed a gray MATERIAL: no recipe uses seeds, so `is_ingredient` was false and the plain kind pill (gray) drew. Now any kind that reads MATERIAL is yellow; the extra yellow pill still only for ingredients of another kind. Preset `hud_tip_material_dust` now shows seeds.
- 17 Dec (Nate): resources no recipe uses (seeds etc.) now read CONSUMABLE in light purple (FF 55 FF); ingredients keep yellow MATERIAL. `kind::material_kind` decides; foods stay FOOD.
- 17 Dec (Nate): seeds and saplings (placed, used up) are CONSUMABLE even when the bag can place them; green NATURE pill (chat Green) on seeds, saplings, flowers (`kind::is_nature`). Rebase onto #1528 (COLORFUL) if it merges first: same header pill code.
- 17 Dec (Nate): NATURE now covers every item that places a Leaf or Plant block, plus seeds, saplings and flowers (derived from block material in `kind::is_nature`). Preset `hud_tip_nature`. Earth/grass blocks, logs and stone are not NATURE.

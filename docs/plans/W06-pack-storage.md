# W06: Pack and storage polish

Wave 2. Goal: the Pack works end to end with 36 slots (hotbar 0 to 8, storage 9 to 35, #254), and drop tooltips show
W05's skill and attribute.

## Owns
- `crates/terrane_app/src/hud/pack.rs`
- `crates/terrane_app/src/hud/model.rs` (sole owner; W07 asks first)
- `crates/terrane_app/src/hud/tip.rs`
- `crates/orvale/src/gameplay/inventory.rs`

## Read first
`docs/game/HEARTHBOOK.md` (Pack section if present), `docs/engine/APP_STRUCTURE.md`, the W03 results for the Pack.

## Steps
1. Run the presets `hud_pack`, `hud_storage`, `hud_drag`, `hud_tip`, `hud_tip_gear`, `hud_tools`, `hud_tip_tool`. Look at
   each PNG. Write every defect in the session log with its preset.
2. Fix the defects in `inventory.rs` first, as tests. Cases: move a stack from hotbar to storage and back; merge two
   stacks of the same item; a full bag refuses the move without losing items.
3. Fix the drag and drop visuals in `pack.rs`. Keep the Pack's glass background and the gear column as they are (Nate, 4 Dec).
4. Tooltip: call W05's `drop_summary` in `tip.rs` and show "skill · attribute +points" on one line under the item name.
   If W05 has not merged, leave this step out and say so.
5. The item title stays hidden while the Pack is open (#315). Do not undo that.

## Tests
- `cargo test --release -p orvale inventory`
- `cargo test --release -p terrane_app` (headless menu tests)

## Capture
`hud_pack`, `hud_storage`, `hud_drag`, `hud_tip`, `hud_tip_gear`, `hud_tip_tool` before and after. Show the before and after
pictures to Nate in the project chat.

## Done when
Every preset above has been looked at, the defects found are fixed or listed as not fixed, and the inventory tests pass.

## Not in scope
Crafting (W07). The Hearthbook (W09). Sounds for moves (W08 owns the keys).

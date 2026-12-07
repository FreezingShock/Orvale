# Flowing water: source blocks and levels (7 Dec 2026)

Status: Decided

- Water has a source (`Block::Water`, never drains, generated at sea level and in rivers) and eight flowing levels
  (`block::FLOW_BASE` = 72 to 79, amount 1 to 8). Amount 8 is a full non-source cell, used for falling columns.
  The surface of amount `a` sits at `a / 8` of the cell. The ids come after the game's 72-entry block table so no id moves.
- Rules (`terrane_core/src/fluid.rs`): a cell above any water is falling (8). Otherwise it takes one step down from its
  best horizontal neighbour (source gives 7). A falling cell gives nothing sideways until it lands on something solid,
  so a column does not spread out level by level. Nothing is written below y = 0.
- Work runs only from edits (a break or placement touches the cell and its six neighbours). Generated water never
  changes on load. The app spends `FLUID_BUDGET` = 4096 cell checks per worker pass; the final state does not depend on
  the budget (tested).
- Body: `in_water` means the body touches any water (wading and swimming, as before). `submerged` means the eye is
  under the surface of its cell. Only `submerged` turns on the underwater view. This replaces the fixed SEA + 0.88 test.
- Sources cannot be broken or placed, so a flow with no source drains only when an edit removes what fed it.

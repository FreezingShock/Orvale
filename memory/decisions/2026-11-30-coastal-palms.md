# Palms stand on dry shore sand; no palm touches the sea

Status: Decided

Palms grow on sand above the waterline, with the trunk on sand and all palm blocks over ground that is dry in their cell. Fronds that would reach over water are dropped, at every level of detail, so the coarse water surface agrees with the fine one.

**Why:** the style lab's palms sit on sandy shores. The water surface check (`coarse_cells_are_water_wherever_fine_water_is`) fails if a coarse leaf sits over fine water.

**How to apply:** palm placement is in `gen.rs` (`plant_trees`, `far_carpet`, and the `put` closure). Use `cell_is_dry` for any new shore vegetation.

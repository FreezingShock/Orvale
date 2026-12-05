# Tree density is noise-driven per biome

Status: Decided

Tree density is a function of (x, z) only: forest, autumn and pine woods use a slow `wood` field, and meadow uses a `grove` field. This gives thick woods, scattered groves and open glades, with no chunk-order dependence. The planting gate is `MAX_TREE_DENSITY` (0.95). The landmark clearing applies to near and far trees alike.

**Why:** Nathan asked for dense woods in some areas and open ground in others, with more trees overall. A flat per-biome density could not do both.

**How to apply:** change density in `terrain.rs` (`column_with`), not in the planting code. Keep `MAX_TREE_DENSITY` above every biome value.

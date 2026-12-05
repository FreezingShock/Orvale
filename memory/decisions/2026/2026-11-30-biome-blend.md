# Grass colour blends across biome borders

Status: Decided

Grass and broadleaf foliage take a colour blended from the nearby biome colours. Each column's colour uses soft
weights from the fields that pick its biome, so the blend is deterministic and continuous. The renderer samples
each grass corner as the average of the four columns around it, so faces that share a corner share its colour.

**Why:** Nathan asked for biome borders as smooth as possible. Flat per-block colours made hard edges at every border.

**How to apply:** change the blend in `terrain.rs` (`column_with`), and the corner sampling in
`terrane_app/src/ground_color.rs`. Keep blended blocks to the grass ids; other blocks keep the palette colour.

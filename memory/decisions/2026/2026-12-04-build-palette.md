# Build palette: number keys pick the block a placement puts down

Status: Decided

**Decided:** placement uses a small palette in `crates/orvale/src/palette.rs`: slot 1 is cobble (the old fixed
block), slot 2 is glass. The keys 1 and 2 pick the slot, outside chat and menus. The app sends the block with the
place command (`Cmd::Place { block }`), and the worker writes it.

**Why:** the coordinator asked for glass placeable from the hotbar in Creative. The gameplay hotbar (the bag in
`orvale::gameplay`) is not wired to any key yet, so placement could not read a bag slot. A palette is the smallest
thing that works now.

**Not done:** the bag hotbar is still unconnected. When it is wired, the palette should read the bag's selected
slot instead of the fixed list. No HUD shows the picked block yet.

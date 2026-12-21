# Garden brief

Every Garden build thread reads this file and `GARDEN_SITE_PLAN.md` at start, then writes a Brief before any blocks go down
(`docs/world/BUILDING.md` section 0: palette, story, interior). Check work with `tools/snap_site.sh <kind>` and the
`garden_layout/audit_buildings.rs` tests; send the contact sheet to Nate before polishing.

## Story
The Garden is a farming Hold: a small town round the spawn plaza, with fields, orchards and mills round it to the mountain
rim. Its folk are growers, a cook, a weaver, a fletcher and an old lorekeeper. The Garden is lived in and tended, with
nothing ruined.

## Palette
- **Walls:** spruce and oak planks with log frames, and stone-brick or cobble plinths.
- **Roofs:** thatch on houses and mills, and plank stairs on barns.
- **Paths:** see the hierarchy below.
- **Light:** lanterns on posts and hanging lanterns. Use the sunset palette: blue-purple shade, never black.

## Path hierarchy
- **Avenue:** the town spine, in stone.
- **Field paths:** packed path, gravel and coarse dirt.
- **Door paths:** a cobble apron at the gate, then gravel-brick pavers, then packed path, with a flared mouth into the
  main path. Use a slab of the same material wherever the ground steps up a block.

## Building standards (Nate's repeat asks)
- **Roofs:** every roof stair has an upside-down stair under it, so the roof reads solid from below.
- **Flowers:** flowers stand on full blocks or in pots, never on slabs or on top of barrels or planks.
- **Slabs:** no slab is upside-down by mistake.
- **Interiors:** rooms are uncluttered, with a clear walk from the door to the bed and the job block.
- **Doorways:** no tree or prop in front of a door, and the door faces a path.
- **Yard walls:** a house has one ring of yard wall with a gate on its front, and never doubled walls. The wall is
  one block high (the house shows over it), with a lantern on every fifth post cell. No ground plants grow on the
  ring or beside it, or tall grass hides it.
- **Before shipping:** see every building from outside: approach, side, doorway and from above.

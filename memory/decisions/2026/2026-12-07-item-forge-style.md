# Item style: the forge (tools, swords and materials)

Status: Decided (Nate picked style C of three mockups, 7 Dec 2026: "these are great").

- Tools, swords and materials are fine voxels on one grid: a sixteenth of the model's unit (`item_forge::CELL`). A tool
  is sixteen voxels long. This is finer than the 1/10-block world voxels on purpose: the art must read in a 64 px icon.
- Tools and swords are pixel patterns (`item_forge.rs`, roles in its module notes) extruded with a bevel: three voxels
  thick in the core, one at the edges. Rim light is built in (shine on upper-left edges, deep tone on lower-right).
- Eight metal swatches by tier: wood, stone, iron, Sunbrass, Azure Steel, Glow Steel, Rime Diamond, Verdant. Each tier
  has its own silhouette, not only its colour. Tiers 1 to 3 have no glow; tiers 4 to 8 each have a glow colour.
- Glow is an accent: `G` inlays and `E` gems are unlit. In icons (`terrane_app::icon_bake`) their light spills: the
  outline beside them takes half their colour and a soft halo is baked around them. Baked once per item, no per-frame
  cost. Drops keep their halo in the item's glow colour; held items draw glow boxes unlit.
- Materials are shapes on the same grid: ingots (alloys with a glowing seam), three-bar stacks, a brilliant-cut diamond,
  an emerald crystal, rough lumps (coal, lapis with gold flecks, ember with hot cracks), dust piles with glowing
  grains (Redspark, glowstone dust), a log, a stick, a sap drop, a pearl, a honeycomb.
- A model may have up to 320 voxels; the drop's per-voxel rim limit (`VOXEL_OUTLINE_MAX`) was raised from 160 to 320.
- Blocks (`cube_pieces`) and armour are not part of this style; other threads own them.
- Mockups and screenshots: `/mnt/project-files/item-style/`.

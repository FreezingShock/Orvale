# Block icons and held blocks paint the world's block art

Status: Decided (7 Dec 2026, Nathan, thread "Make block icons and held blocks match world art": "fix how the blocks
look in the creative menu and when holding them ... fix this from now on").

**What:** a cube block's icon (bag, hotbar, creative menu, tooltip) and its held or dropped model are built from the same
pixels the world shows. Each face is a grid of 16x16 plates, one per texel, and each plate's colour is
`terrane_core::art_paint::paint`, the CPU twin of the block shader's pattern code (`pattern`, `pattern_mean`, `surface`
in `terrane_app/src/shader.wgsl`). Glass uses `art_paint::glass` (rim and glints from `fs_glass`). The old hand-drawn
cube models (grass cap, log end rings, ore specks, lamp frame, brick mortar, plank seams) are gone: the art draws them.

**Why:** the icons and the held blocks were flat colours, so they did not match the textured world. A second
hand-drawn look per block would drift again. One paint function, used by the icon, the held model and the drop, makes
new blocks match automatically as soon as they have art in `block_art::art_for`.

**Rules that follow**
- Structural: `item_look::cube_pieces` sends every patterned or glass cube through `texel_pieces`. Flat blocks stay one box.
- Leaves keep their tuft model (their art is flat; the leaf pass draws the holes in the world).
- Lanterns, plants and the other fine-voxel models are unchanged: they already use the same sprite data in the world.
- A box holds one colour, so a corner cube belongs to one face. The top and bottom faces own the corners, and the z faces
  leave their outer columns to the x faces. A side's top and bottom texel rows, and a z face's outer columns, are drawn
  by the neighbour; that is the one approximation.
- The icon paints a block at the origin (its pattern in the world at cell 0,0,0), with no fade and no baked light.

**Guards**
- `item_look::a_patterned_block_icon_is_its_world_art`: every patterned or glass cube's plates match `paint` texel by
  texel (fails if a block falls back to flat colour).
- `item_look::the_shader_pattern_numbers_match_the_enum`: the shader's `P_*` numbers must match `Pattern`.
- `art_paint` tests: hash and pattern checks, nothing goes black, glass rim and glints.

**Not covered:** the Rust port is checked by hand against the shader, not by a GPU golden image. A future GPU capture
compare would close that gap.

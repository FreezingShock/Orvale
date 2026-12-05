# First-person hand: narrow view by remap, not a second projection

Status: Decided (4 Dec 2026)

The hand is drawn as if seen through a narrower lens (`HAND_FOV_DEG` = 55 against the game's 70). It does not have its
own projection matrix. Its points are scaled in x and y by `tan_main / tan_hand` and placed in the camera's axes, so the
game's own projection gives the narrow lens's screen position exactly (`x_ndc = k x / (z tan_main) = x / (z tan_hand)`).
Its pass clears the depth first, which gives it a separate depth range and means it never clips into a wall.

Why: a true second projection needs a second globals buffer and bind group, which changes the shared render setup
(`render/setup.rs`, `render/mod.rs`) that the lighting and sky threads edit. The remap gives the same pixels with no
change there. The test `the_narrow_view_lands_where_its_own_projection_puts_it` checks the equivalence.

Cost: the remap happens on the CPU per frame (a few hundred triangles, negligible). If the hand ever needs its own
depth precision or a different near plane, move to a second bind group then.

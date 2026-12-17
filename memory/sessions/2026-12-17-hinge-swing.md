# 2026-12-17 Hinge swing: one helper, true normals, trapdoor turn

## Made
- Cause of the bad light on a moving door/gate: the swing pass (`actor.wgsl`, kind `PROP`) took its face normal from screen derivatives (`cross(dpdx, dpdy)`). Those are wrong along every triangle edge and voxel step, so a swinging leaf showed dark bands and bright edge lines. `Frame::boxes_prop` computed the true rotated normal and threw it away.
- Fix: `actor::prop_kind` packs the true normal into the vertex kind (4 + code/2048), the shader decodes it (`is_prop` replaces `== PROP`). Same lighting terms as before, now with the right normal.
- One shared helper: `orvale_core::hinge::boxes` (voxels to swing boxes with hidden faces) used by doors, gates and trapdoors. `terrane_core::swing::Swing` now has a 3D pivot and an axis (`Swing::about_y`, `quarter_turn` picks the turn direction from old and new bounds). `app/swings.rs` turns about the axis.
- Trapdoors now swing about their hinge edge (`trapdoors::swing`, `trapdoors::toggle`), queued like gates.
- Capture aid `TERRANE_SWING_SLOW=<k>` slows turns k times (software renderer frames are 0.5 s). Door lab gets a gate; `docs/workflow/input-scripts/hinge_swing.input`.

## Verified (and how)
- Unit tests: hinge, swing quarter turn, trapdoor all 16 states, door/gate swing tests, terrane_core boundary guard, terrane_app actor tests.
- Headless lavapipe run of hinge_swing.input in the door lab: door and gate mid-turn lit flat and even like at rest; screenshots in /mnt/project-files/hinge-swing/.

## Not verified
- Real GPU look (GPU check pending). Trapdoor mid-turn angle not seen on a clean frame (lavapipe frame time); only start and end.
- The turning leaf has no baked block light or contact AO; the standing prop does. A small step at lock-in is possible in a lamp-lit room.

## Next
- If the lock-in still pops on the PC, feed the prop's baked light and AO sides into the swing vertices.

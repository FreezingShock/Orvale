# Decision: block editing controls in the app

Status: Decided (3 Dec 2026, thread "Add block breaking, placing and saved edits", app wiring)

## Decisions
- Left click breaks the one block the aim meets. It replaces the old radius-3 crater (`worker::dig`). Coordinator's call: editing is at block scale.
- Right click places `PLACE_BLOCK` (Cobble) on the face the aim meets. One fixed block until the hotbar chooses. Constant in `worker.rs`.
- Reach is 6 blocks (`REACH`). Only blocks at or above y = 1 are editable. A placement needs a face: an eye that starts inside a block has no target (`edit_hit` requires an entered face).
- A placement is refused when its cell overlaps the player's body: 0.3 half-width, 1.5 below the eye, 0.2 above. These numbers are copies of the player's. The player thread owns the real body and must keep them in step (`worker::overlaps_player`).
- Aim: the UI sends `Cmd::Aim` each frame while the mouse is captured and no menu is open (capture poses aim too). The world thread finds the target and sends `Msg::Target` only when it changes. The UI never reads the `World`.
- Every edit takes the chunks `edit::touched` names out of `sent`, so the next pass re-meshes them.
- Outline: 12 edges as a line list, one flat colour (`CREAM`, the Orvale cream), no lighting, 0.004 blocks outside the block so it does not fight the faces. Drawn after the water pass.

## Known limits
- A line is 1 px wide. At distance or on a small screen the outline is faint. A thicker outline would need quads, a separate change.
- The outline and edits follow the camera for now (`player.pos`). They follow the player's eye once the player thread lands.

**Why:** The fixed points say editing is at block scale. The aim lives on the world thread because only that thread owns the `World`.

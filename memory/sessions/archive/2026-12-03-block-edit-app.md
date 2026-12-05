# Block editing in the app: break, place, outline

## Made
- `worker.rs`: `Cmd::Break`, `Cmd::Place` and `Cmd::Aim` replace `Cmd::Dig`. `break_block` takes out one block. `place_block` puts `PLACE_BLOCK` on the aimed face, with the player-body check. `edit_hit` is the core raycast (reach 6, y >= 1, needs an entered face). `remesh` takes `edit::touched` out of `sent`. The world thread sends `Msg::Target` when the aimed block changes.
- `app/input.rs`, `app/mod.rs`: left click breaks, right click places (`on_place`), both with `aim()`.
- `app/frame.rs`: `update_aim` sends `Cmd::Aim` each frame; `Msg::Target` goes to `gpu.set_outline`.
- `render/mod.rs`, `render/setup.rs`, `render/draw.rs`, `shader.wgsl`: the outline pipeline (line list, `vs_outline`/`fs_outline`, flat cream), `set_outline` writes 24 points, drawn after the water pass.
- `capture.rs`: preset `edit_target`, standing over the plaza and looking at the paving about 3 blocks ahead.
- Tests: `worker::edit_tests` (break, place on a face, placement refused in the player's body, reach, chunk-edge remesh, eye inside a block has no target).
- Decision: `memory/decisions/2026/2026-12-03-block-edit-controls.md`.

## Verified
- `cargo test --release --workspace`: passes. The app has 35 tests (34 before the eye-inside test).
- `cargo build --release -p terrane_app`: builds with no warnings. `cargo fmt --check` clean on the touched files.
- Capture under `xvfb-run` with software Vulkan (mesa installed in the container): `TERRANE_CAPTURE=preset:edit_target ./target/release/terrane_app 7` wrote `captures/edit_target.png`. The outline shows as a thin cream box on a wall ahead. Copy: `/mnt/project-files/block_edits/edit_target.png`.

## Found while checking
- An eye inside a solid block was aimed at that block, so the outline wrapped the camera and the break would have removed the block the eye was in. Fixed: the aim needs an entered face.
- The first preset pose sat inside the paving. Moved it up.

## Not verified
- Clicking in a running window: no input was sent. Break and place are tested in the worker, not through the mouse.
- The real GPU and the PC's look. The capture is software Vulkan, so judge the look only roughly.
- Visible thickness: lines are 1 px, so the outline is faint.
- The player thread's eye height and body size: the placement check copies 1.5 / 0.2 / 0.3. If the player thread changes them, update `overlaps_player`.

## Next
- Hotbar picks the placed block (replaces `PLACE_BLOCK`).
- A thicker outline, if 1 px reads too faint on the PC.
- Follow the player's eye once the player thread lands (`update_aim`, `aim`).
- PC: run the `edit_target` preset and click once to check break and place.

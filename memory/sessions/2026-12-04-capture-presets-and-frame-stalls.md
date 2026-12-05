# Capture presets, capture size, GPU total, and the plant stall diagnosis

## Made

- **Chat leak (`app/chat_keys.rs`, `chat_preset`):** every pose that is not a chat pose now starts with the box closed, the
  input cleared and an empty log. Before, `chat_box` left the box open and its lines showed in every later pose.
- **Spawn relief (`capture.rs`):** `spawn_relief` is 60 blocks north of spawn, eye 3 blocks up, looking north (yaw -pi/2).
  `spawn_relief_west` is 60 blocks west, looking west. Both look across the open ground and the hills from #261. Before,
  they were 22 blocks from spawn and looked at the village.
- **HUD framing (`capture.rs`):** `hud_drops`, `hud_hotbar` and `hud_title` moved to open paving 14 blocks north of the
  cairn (0, eye, -14), yaw pi/2, pitch -0.4. `hud_drops_close` uses the same spot with pitch -0.3. The old spot (z 12)
  had a dark pavilion wall across the right half of the frame. Other `hud_*` presets keep their old spot.
- **Capture size (`capture.rs` `size_from_env`, `app/mod.rs`):** `TERRANE_CAPTURE_SIZE=<W>x<H>` sets the window's physical
  size in capture mode. Default is still 1280x720. Bad values print a note and fall back. Documented in `docs/REFERENCE.md`.
- **Item-feel pose (`item_feel`):** first-person at the edit_target spot. The app sends one break at the aimed block, pins
  the hand swing, and shows the HUD so the drop draws. The HUD is cleared first, so the only drop is that break's.
  The drop's bounce is short (fall about 0.2 s, bounces about 0.25 s and 0.15 s), so use `TERRANE_CAPTURE_HOLD=0.35`.
- **GPU total (`gpu_time.rs`):** a pass that did not run (the cull pass when the GPU culler is off) no longer enters the
  per-pass medians or the total. Its query slots hold zeros, so `total` read as the time since boot (about 1.3e8 ms). Each
  slot now records which passes ran, and `pass_ms` adds only those, from the earliest start to the latest end. Two unit
  tests cover it.

## Verified (and how)

- `cargo build --release -p orvale_game --locked`: compiles, no warnings.
- `cargo fmt --all -- --check`: clean. `cargo test --release -p terrane_app`: 125 passed. `cargo test --release -p
  terrane_core --test boundaries`: passed. No core file changed.
- Headless capture under Xvfb with lavapipe (software Vulkan, not the PC GPU). Images were viewed:
  - `chat_box` then `hud_hotbar` in one run: no chat box in the hotbar shot. The leak is gone.
  - `spawn_relief`: rolling ground and terraces with the tree line and sky. The hills show.
  - `item_feel`: the broken block's hole, the swung axe, the HUD hotbar. The drop bounce was not checked (not timed).
  - `hud_drops` and `hud_hotbar` at the new spot: open paving, the drop row in the upper third. A dark pavilion pillar
    still shows at the top right.
  - `TERRANE_CAPTURE_SIZE=1440x900` with `chat_box` and `hud_drops`: both PNGs are 1440x900.
- Stall reproduction (headless, `TERRANE_FRAME_LOG_SETTLED=1`, `TERRANE_CAPTURE_HOLD=6`, `preset:plants_forest,plants_meadow`):
  settled windows show `cpu_max` equal to `submit_max` (350 to 650 ms), with `recv_max` and `pump_max` near 0. In the
  streaming windows `submit_max` also tracks `cpu_max`. The stall is inside `queue.submit`, not in the message loop or
  the prop upload. On lavapipe `submit` rasterises on the CPU, so this may not match the PC GPU.

## Not verified

- The Mac and PC stalls (cpu_max 770 to 1454 ms, acquire 44 to 71 ms). No fresh logs from real hardware here, and the logs
  the coordinator quoted were not in this container. The headless stall is a different size and is in `submit`, not in
  `acquire`.
- The GPU `total` fix has no GPU run. Only the pure function is tested.
- The `item_feel` drop bounce is not seen in a shot. It needs the hold to land in the bounce.
- `hud_drops_close` at pitch -0.3 was checked only as an interpolation of the two shots either side of it (pitch -0.4 and
  -0.2). Look at it on the PC.
- The old spot still applies to `hud_pack`, `hud_craft`, `hud_grid`, `hud_drag`, `hud_tip` and `hud_tip_gear`. Their
  framing was not checked.

## Next

- Stall (fix 6): on the PC or Mac, run `TERRANE_FRAME_LOG_SETTLED=1` with `TERRANE_GPU_TIME=1` on the plant presets, then
  read `submit_max` against `cpu_max`. If `submit_max` tracks `cpu_max`, the GPU queue is full. Then look at the per-frame
  shadow redraw (`shadow_dirty`) and the plant draw count. Do not change the frame log's `cpu` definition without a note
  here: it counts submit as CPU work.
- Confirm the drop bounce: `TERRANE_CAPTURE=preset:item_feel TERRANE_CAPTURE_HOLD=0.35` on the PC.
- Look at `hud_drops_close` and the `hud_pack` family on the PC, and move them to the open spot if they need it.

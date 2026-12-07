# F3 debug info: rebindable key and the missing fields (5 Dec 2026)

## Made
- The info key is an action now: `Action::Info` in `keys.rs`, default `F3`, rebindable on the Controls tab
  (`orvale/src/settings.rs`, `key_info`). The settings arrays grew from 10 to 11. A settings file without the key
  falls back to F3, so existing saves keep working.
- `hud/readout.rs` panel rows: Target (name and id of the block the aim meets), Target cell, Draw calls, Chunks drawn,
  Triangles, View distance, Gen threads, Version. The Ping row from #306 stays.
- `readout::Info` is sampled four times a second in `app/chat_keys.rs` (`sample_readout`, `READOUT_INTERVAL`), not
  every frame. A capture samples every frame, so its picture shows the frame it was taken from.
- The block name is looked up in the game (`orvale::blocks::def`) in `chat_keys.rs`. `readout.rs` only takes the name.
- Biome, world memory and mesh queue (rows Biome, World memory, Mesh queue). The world thread sends `Msg::Stats`
  (`WorldStats`: memory, queued chunks, biome of the column under the eye) every 250 ms (`worker.rs`). The biome is
  read from the generator's column cache through an empty `shared_for(&[])` snapshot, so the stats copy no chunks.
  Biome names come from `orvale/src/biome_names.rs`.
- Capture preset `fps_aim` (above the plaza, looking down): the Target row shows `gold_leaf (id 15)` at seed 7.

## Verified (how)
- `cargo fmt --all -- --check`; `cargo test --release -p terrane_core --test boundaries` (guard passes, no new break).
- `cargo test --release -p terrane_app`: 141 pass, 3 ignored.
- `cargo build --release -p orvale_game -p orvale_launcher --locked` builds (Linux).
- Headless capture under `xvfb-run` (lavapipe): `fps_counter` and `fps_debug` show the coordinate plate, the FPS plate
  and the panel with real draw calls (8), chunks drawn (1295) and triangles (0.09 M). Looked at the PNGs.

## Not verified
- The biome for the spawn column reads "Marsh" at seed 7 (checked only on the capture). Not yet compared with the map.
- The Target row uses the block table's name. When the content catalogue (#311) lands, it should show the namespaced id and kind.
- The key rebind on the Controls tab and F3 in a real window: not pressed. The capture sets the panel state directly.
- Windows and macOS builds: not built here. The change uses egui and std only.

## Next
- Aim capture: a preset that looks at the cairn so the Target rows show a name and id.
- Biome and mesh queue: read them from the world thread in a sample message, not from the render thread.
- PC run: press F3 and rebind it in Controls. Check the panel against the hotbar.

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

## Verified (how)
- `cargo fmt --all -- --check`; `cargo test --release -p terrane_core --test boundaries` (guard passes, no new break).
- `cargo test --release -p terrane_app`: 141 pass, 3 ignored.
- `cargo build --release -p orvale_game -p orvale_launcher --locked` builds (Linux).
- Headless capture under `xvfb-run` (lavapipe): `fps_counter` and `fps_debug` show the coordinate plate, the FPS plate
  and the panel with real draw calls (8), chunks drawn (1295) and triangles (0.09 M). Looked at the PNGs.

## Not verified
- Target row with a block in the aim: no capture aims at a block, so only the empty ("none") case was seen.
- The key rebind on the Controls tab and F3 in a real window: not pressed. The capture sets the panel state directly.
- Windows and macOS builds: not built here. The change uses egui and std only.
- Biome, memory and the mesh queue are not in the panel. Biome needs a column query on the world thread; memory and
  the mesh queue have no value on the app thread yet.

## Next
- Aim capture: a preset that looks at the cairn so the Target rows show a name and id.
- Biome and mesh queue: read them from the world thread in a sample message, not from the render thread.
- PC run: press F3 and rebind it in Controls. Check the panel against the hotbar.

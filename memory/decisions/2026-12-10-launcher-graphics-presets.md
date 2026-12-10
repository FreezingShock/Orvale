# Launcher graphics presets and "Test this PC"

Status: Decided (the thresholds part is superseded by 2026-12-10-graphics-test-thresholds.md, the values by 2026-12-10-graphics-preset-values.md)

## Decision
The launcher gets a Graphics sheet (second icon in the icon row) with three presets, Low, Medium and High, and a
"Test this PC" button that runs the game hidden on three fixed views and recommends one.

- A preset sets five settings: render distance, detail levels, leaf quality, cloud quality, smooth lighting. Nothing else.
  Low 4 / 4 / Fast / Off / off. Medium 6 / 5 / Balanced / High / on (equal to the Windows default). High 8 / 6 / Fancy / High / on.
- Choosing a card shows each setting that would change ("6 chunks to 8 chunks"). Only the Apply button writes the
  settings file. The test never applies anything; it picks the recommended card so Apply shows the change.
- The test reuses capture mode and the frame log: `TERRANE_CAPTURE=preset:spawn,leaves,far_view`, hold 6 s, no pictures,
  1920x1080, vsync off by capture's own rule. No new game code, and no new camera path.
- It runs Medium first; Medium smooth with 25% headroom tries High; Medium not smooth tries Low. At most two runs.
  Smooth = 60 fps average and a 95th-percentile frame under 25 ms. Only `quiet=1` frame-log windows count; fewer than two
  is an error, not a guess.
- Each run reads its own settings from `<config>/bench/settings.txt` through a new variable, `ORVALE_CONFIG_DIR`, so the
  player's real settings are never read or written by a test. The test copies the player's settings and overrides the
  five values, vsync, the frame cap and the battery saver.
- It refuses to start while the game is open, an update or the panorama bake runs, or the checkout is behind.

## Why
- Capture mode already holds a pose, draws without a picture and writes a frame log, and it is what the PC GPU check uses.
  Building on it avoids a second benchmark path in the game, which several threads are editing.
- A ladder of at most two runs keeps the test near a minute on a typical PC, where testing all three presets would take three.
- Three poses cover what costs frame time here: the village (many small meshes), the forest (leaves, the biggest
  triangle count) and the high view (the farthest rings).

## Not decided
- Whether the game's own Options > Graphics page should also show the preset chips. Not done here.
- The right thresholds and preset values. They have not been run on a GPU. The PC run decides them.
- Mac: Medium keeps clouds High, while the Mac default is Low clouds. A Mac shows "set by hand" until a preset is applied.

## Supersedes
Nothing. `memory` note "Quality presets: 3 (Nate, 5 Dec)" had no code behind it before this.

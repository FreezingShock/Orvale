# Season pill takes the season's colour (4 Dec 2026)

**Asked by:** Nate, via the coordinator: "color this based off season". The season pill's icon and name were gold in
every season, and winter should not be gold.

## What changed

- `crates/orvale/src/seasons.rs`: `COLOURS`, the four season colours (spring green, summer gold, autumn rust, winter
  icy blue), in the order of `NAMES`. This is the one source.
- `crates/terrane_app/src/app/sky.rs`: the season pill's icon and season name take `seasons::COLOURS`. The day and time
  stay cream.
- `crates/terrane_app/src/menu/pause.rs`: the pause menu's season chip reads the same table, so the two always match. The
  chip's colours are unchanged, because the table holds the same values.

## Verified

- `cargo fmt --all -- --check` and `cargo build --release -p terrane_app` pass. The build needs `libasound2-dev` and
  `pkg-config` in the container: main's audio code pulls in `alsa-sys`.
- Headless captures: `season_winter` shows an icy blue pill, `season_spring` a fresh green. `pause` shows the autumn chip
  in the same rust as before.

## Not verified

- Summer and autumn on the pill were not captured. The autumn pill uses the rust of the chip, which the pause capture
  shows. Summer uses the same table.
- The colours on the PC display.

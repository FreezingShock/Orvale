# Export the sky as pictures

`--export-sky` writes Orvale's sky as panoramas and cube faces for use outside the game (first made for a Roblox sky).
It opens no window, builds no world and touches no saves. It draws with the game's own shader functions and clock, so
after a change to the sky, run it again and the pictures follow.

```sh
cargo build --release -p orvale_game --locked
target/release/terrane_app --export-sky /tmp/sky        # about 5 minutes on a cloud box
```

| Option | What it does |
| --- | --- |
| `--sky-day <0-95>` | Day of the year. Default 60: the middle of autumn, a full moon |
| `--sky-seed <seed>` | World seed, which places the stars and clouds. Default 7 |
| `--sky-as-played` | Keeps the sun, the moon and each hour's own clouds, to compare with game screenshots |

## What comes out

- A folder for each named time (the six in the pause menu, Dawn and Dusk) and each halfway point: `pano.png` and
  `px nx py ny pz nz.png`. The shared cloud cover is the one at noon.
- `sun-and-moon/`: the discs, and the discs with their glow, as see-through pictures.
- `test/`: a flat colour and a name on each face, for checking directions.
- `sky.json`: hours, directions, light, fog and picture sizes.

## How it works

- `crates/orvale_game/src/sky_export.rs` picks the times and the date. `crates/terrane_app/src/app/sky_export.rs` draws,
  with entry points in `sky_export.wgsl` behind `atmosphere.wgsl` and `post.wgsl`.
- The film curve and colour grade are in the pictures. The vignette, bloom and god rays are not.
- Two bits of `sky_diag` (32 and 64) leave out the sun's disc and its tight glow. The game never sets them.
- The clouds are drawn in a pass of their own, because their cover follows the clock and would differ at each hour.

# Session: 25,000-block world border (7 Dec 2026)

Thread: "Add a 25,000-block world border". Asked by nate: limits on the world in each direction of spawn, 25,000 blocks.

## Made
- Engine: `terrane_core::bounds::Limit` (a square centred on the origin). Generic: no game names, the game passes the number in.
- Game: `orvale_core::WORLD_HALF = 25_000`, the only place the size is set.
- Generation: `Generator::outside` / `generate` return air for a chunk that does not overlap the border. `World::ensure`
  and `World::prepare` skip the disk cache for those chunks and never write them to it. `World::with_limit` sets it.
  `bounds.rs` added to `gencache::SOURCES` (the generator reads it).
- Streaming: the worker drops chunks past the border from the wanted selection, so none are queued, generated or meshed.
- Player: `Player::keep_inside` clamps the body on x and z after every step, and the camera moves with it. Teleports
  (`/tp`, `/home`, `/back`, the map's Teleport here) clamp in `place_eye`; a teleport past the edge says so in chat.
- Map: the fullscreen view's centre is clamped to the border, a line marks the edge, and tiles wholly past the border
  are never requested from the map thread (`Link::show`).

## Verified (and how)
- `cargo test --release -p terrane_core`: all pass, including the boundary guard and gencache hash test. New tests:
  `bounds::tests` (blocks, edge chunks, clamp) and `world::border_tests` (no generation past the border).
- `cargo check -p orvale_game -p orvale_launcher --locked`: compiles on Linux (needed `libasound2-dev` installed).
- `cargo test --release -p terrane_app --no-default-features`: 237 pass.

## Not verified
- Not run in the game. No screenshots of the border line or the clamped map.
- Not checked on Windows or Mac; CI does that.
- Digest check (seeds 7, 2026, 1) not run. Inside the border the generated chunks should be unchanged, but that is unmeasured.
- Minimap is not clamped; it follows the player, who cannot leave the square.
- Chunks that straddle the border still generate in full (they overlap the square), so the world ends at the chunk
  boundary, not sharply at 25,000. Blocks past the edge in a straddling chunk are generated.

## Next
- Confirm the border line and the clamp by eye (headless capture or PC run).
- Map thread (`Speed up and refine the world map`) owns map files: #567 and #568 touch map/draw.rs and map/mod.rs.

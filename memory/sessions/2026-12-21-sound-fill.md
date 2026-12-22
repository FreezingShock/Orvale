# Filling out the game's sound (21 Dec 2026)

## Made
- `sound/actions.rs`: `Sound::Act`, 18 hand sounds. Till, sow, scoop, pour, fishing cast/reel, plates and breath were
  silent; ignite, snuff, eating and fence gates borrowed another sound; nibble and bite had only a splash.
- Ambient spots `Hawk`, `Surf`, `Cicada`, `Ice` for biomes that had only wind; maple-spruce and old growth now get the
  owl and woodpecker.
- `Msg::Plate` from the world thread so a plate clicks where it moves.
- No approved sound was retuned. Menus, popups and the biome card were not touched (other threads own them).

## Verified
- `cargo test -p orvale_core -p terrane_core`: 1543 passed. `cargo check --workspace --all-targets` passes (Linux).
- Levels measured with `examples/sound_levels`; new sounds set under a block break.
- Cost (cloud machine, release): 22 sounds render in 58 ms and add 3.8 MB to the warmed cache (56.4 MB in all).
  Ambience update is 68 ns a frame.

## Not verified
- Nobody has heard any of it. Not run in the game, so the event wiring is compiled but not seen working.

## Next
- Nate's ear: listening page `sound-fill/listen.html`. Still without sound: the biome card (ask its owner for an event).

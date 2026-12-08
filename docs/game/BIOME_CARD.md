# Biome entry card

When the player walks into a new biome, a small themed plate appears under the season pill (top centre) and names it.
The name reveals from the centre outward, and two flanking lines reach out from either side and fade to clear.

Code:
- `crates/orvale_core/src/biome_entry.rs`: the rules (dwell, cooldown, gap) and the card's timeline. No graphics.
- `crates/orvale_core/src/biome_names.rs`: the name and the colour of each biome (`color`).
- `crates/orvale_game/src/biome_card.rs`: the card's state, its presets and its drawing (game side).
- `crates/terrane_app/src/game.rs` (`biome_sampled`, `biome_preset`, `biome_card_ui`): the engine's hooks, with no-op
  defaults. `terrane_app/src/app/biome.rs` only forwards the sample and the preset. The card is drawn in the chat's
  egui pass, next to the sky HUD.

## When a card shows

- The sky already samples the biome under the player every 0.5 s (`watch_biome`). Each sample goes to
  `BiomeEntry::observe`.
- The first sample sets the starting biome and shows nothing. A new world does not announce its spawn.
- A new biome must be stood in for `DWELL` (2 s) before it counts. Walking along a border and back shows nothing.
- A biome cannot show again within `COOLDOWN` (15 s) of its last card. It was 90 s, which stopped a second visit to
  a biome from showing in a normal walk. Dwell still stops a border flicker from ever counting.
- Every new entry that passes dwell and cooldown shows. A card that starts while another is on screen replaces it
  and restarts (there is no gap or queue).
- Captures never count entries. Their presets set the card directly.

## Timing

Fade in 0.25 s, the name reveals over 0.55 s, the lines reach full length from 0.15 s to 0.85 s, hold 3.4 s, fade out
0.6 s. About 4.25 s in all (it was 3.25 s, too short to read at a walk).

## Colours

Each biome has its own colour (`biome_names::color`). It sets the plate border, the inner rule, the flanking lines and
the name. The plate itself is the Orvale night colour, so the card reads on any biome.

## Captures

- `biome_card`: a settled card (Autumn woods), 1.6 s in.
- `biome_card_enter`: the same card 0.42 s in, with the reveal and the lines partway out.

Run: `TERRANE_CAPTURE=preset:biome_card,biome_card_enter xvfb-run -a -s "-screen 0 1280x800x24" ./target/release/terrane_app`.
Output goes to `./captures/`. Linux needs `libasound2-dev` and the xkb X11 libraries for the window to start.

## Not yet

- Only one card shows at a time. A new entry replaces the card on screen; a card is never queued.
- The name reveal is a clip that wipes from the centre, so letters are cut at the edge mid-reveal. A softer mask would
  look better; not done.
- Not seen on a GPU. The captures are from Xvfb on Linux (software rendering).

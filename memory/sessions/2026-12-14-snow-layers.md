# Snow layer blocks (14 Dec 2026)

## Made
- `orvale_core::snow_layers` (seven span blocks of the snow block, stack/peel/lay/melt rules, lab, tests); blocks, creative, variants,
  item look, carpentry art, model groups for the aim box.
- Worker: peel on break, thicken on use, layer pops off when its support breaks, `snowfall` bursts (`Cmd::Snowfall`), `TERRANE_SNOW_LAB`.
- App: `Weather::snow_bursts`, toggles `TERRANE_SNOW_LAYERS`, `TERRANE_SNOW_SHADER`; capture `snow_lab`; `World::is_loaded`.

## Verified (and how)
- `cargo test --release` for terrane_core (363), orvale_core (1073), terrane_app (393+4 new): pass.
- Lavapipe captures: `snow_lab` (all depths at the right height, resting on a leaf, a slab, stacks) and `weather_snow` (plaza covered in layers, trees and roofs).

## Not verified
- Real GPU look; feel of walking up layers (collision is the full depth); remesh stutter in play on the PC (about 1.7 bursts a second at most, one chunk each; a burst's CPU time is tens of microseconds in the test).
- Right-click stacking and break by hand in the live game (logic is unit tested, input path is the carpets').

## Next
- PC look and a play check; decide whether a lone layer should be walk-through; natural depth cap 4.

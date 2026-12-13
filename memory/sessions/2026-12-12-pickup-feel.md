# Pickup feel (12 Dec 2026)

## Made
- Chain chime: pickups within 0.9 s of each other climb (`hud/pickup_feel.rs` `Chain`, `Event::ItemPickupRise(1..3)`,
  `Ui::ItemPickupRise1..3` = the base chime 2, 4 and 6 semitones up). A pause resets it.
- Pop: sparks at the player's centre in the item's colour, more per chain step, a ring from step 1
  (`orvale_core::pickup_fx`, on the one particle pool; the app drains `Hud::pickup_bursts` like enchant bursts).
- Glint: a resting drop within 14 blocks throws one small glow particle every ~3.4 s, offset by its phase (`Hud::glints`).
- Zip-in: the flying item swells a little at lift-off and shrinks into the player (`Flight::scale`).
- Hotbar: each key that gained items from a pickup bumps (existing `pops`).
- Bob and the arc flight already existed and are unchanged.
- Script `docs/workflow/input-scripts/pickup_feel.input`.

## Verified
- `cargo test -p terrane_app --lib hud` 123 pass; `cargo test -p orvale_core --lib` pickup_fx and sound tests pass.
- Release build and the script run under Xvfb + lavapipe: it runs; the software renderer does 3-4 fps, so shot timing is off.

## Not verified
- Not seen working on a GPU: the glint, pop and zip-in need a real run. Captures here are inconclusive.
- Chime pitch steps never heard. Bench not run (glint loop is a pass over drops within range, once a frame).

## Next
- PC GPU check of `pickup_feel.input`; tune glint rate and spark count by eye.

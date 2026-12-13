# Creature behaviour polish and plan (13 Dec 2026)

## Made
- Wandering hostiles steer round obstacles with `clear_way` instead of stopping at them (`hostile.rs` `wander`).
- `docs/game/CREATURE_PLAN.md`: Hare, Stag, Dune Scarab proposal with mockup.

## Verified
- `cargo test -p orvale_core --lib creatures`: 51 passed. Not seen running, not captured.

## Not verified
- Feel on a GPU. Pathing is still local steering; no search for the last seen spot, no zombie idle animations.

## Next
- Nate's answers on the new creatures. A zombie search-last-seen state (`Mind::Search`) and idle animations.

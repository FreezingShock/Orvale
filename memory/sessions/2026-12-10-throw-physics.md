# Throw dropped items with physics (10 Dec 2026)

## Made
- Q throws one unit out of the hand along the look direction: forward speed 6 blocks/s, a 2 blocks/s kick up, a
  small deterministic spread. The item then falls, bounces twice at half speed, and slides to rest under friction.
- `terrane_core::toss` (new, no dependencies): fixed 1/20 s ticks, gravity 16, air drag 0.98 per tick, ground drag
  0.6, box collision with solid blocks per axis. Engine code, no game names.
- `hud::Hud::throw_slot` replaces `drop_slot`. `step_tosses` runs each frame before pickup. A thrown item cannot be
  picked up for 2 s after the throw (`TOSS_PICKUP_DELAY`) and is not attracted while in the air. Merging skips it
  until it rests. Ordinary drops (breaks, the 0.6 s pickup) are unchanged; `Drop` now stores its own `pickup_at`.
- Scripted check: `docs/workflow/input-scripts/throw_arc.input`.

## Verified
- `cargo test -p terrane_core --lib toss`: 6 tests pass (arc, bounce and rest, wall, same result at two frame
  rates, refused launch inside a block, friction).
- `cargo test -p terrane_app --lib hud`: 118 pass, 3 ignored (the drop test was rewritten as two throw tests).
- `cargo test -p terrane_core --test boundaries`: pass.
- `cargo fmt --all` applied.

## Not verified
- The release build and the scripted run of `throw_arc.input` (see the PR for the outcome).
- Whether the arc reads well on screen. Needs a look at the captures and a GPU check.
- Thrown items go through unloaded terrain as air, so an item thrown into an unloaded chunk falls until it arrives.

## Next
- Creative and Pack drag-out still delete (no throw); death drops do not exist in the code yet.

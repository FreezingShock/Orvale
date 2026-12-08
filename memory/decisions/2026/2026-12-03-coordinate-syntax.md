# Coordinates in typed commands use Minecraft's syntax

Status: Decided

**Decision:** `/tp` (and any future command with coordinates) reads Minecraft's forms, counted from the feet.
- A plain number is a place on the world's axis. The target is where the feet go.
- `~` plus a number is an offset from the feet on that axis: `~ ~10 ~` is ten blocks up. `~` alone is no offset.
- `^` plus a number is an offset along the view from the feet: x is left, y is up, z is forward. `^ ^ ^5` is five
  blocks ahead.
- A command takes `^` on all three coordinates or on none. `^` does not mix with `~` or plain numbers.

**Where:** the reading and the sums are in `terrane_core::coord` (generic, no game names). The command table
says `Arg::Coord`. The app supplies the feet and the view (`Player::body.feet`, `Player::basis`). After a teleport
the eye sits `EYE_HEIGHT` above the feet.

**Why the feet:** Nate asked for Minecraft logic, and Minecraft's default anchor for `/tp` and coordinates is the
feet. Before this, `/tp` placed the eye, so `/tp 0 47 0` now puts the feet at 47 and the eye at 48.62.

**Unverified:** I did not confirm the exact Minecraft wiki wording for `^`. The choice of feet for `^` follows
Minecraft's default anchor. If Nate wants eyes for `^`, change the `^` origin in `coord::resolve`'s caller.

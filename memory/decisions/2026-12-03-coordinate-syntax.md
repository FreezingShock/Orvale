# Coordinates in typed commands use Minecraft's syntax

**Decision:** `/tp` (and any future command with coordinates) reads Minecraft's forms.
- A plain number is a place on the world's axis.
- `~` plus a number is an offset from the position on that axis: `~ ~10 ~` is ten blocks up. `~` alone is no offset.
- `^` plus a number is an offset along the view: x is left, y is up, z is forward. `^ ^ ^5` is five blocks ahead.
- A command takes `^` on all three coordinates or on none. `^` does not mix with `~` or plain numbers.

**Where:** the reading and the sums are in `terrane_core::coord` (generic, no game names). The command table
says `Arg::Coord`. The app supplies the eye position and the view (`Player::basis`).

**Why the eye:** `/tp` has always set the eye, and `~` counts from the same point. Minecraft counts from the feet.
If Nate wants feet, change the origin in `chat_keys.rs`, not the parser.

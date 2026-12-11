# 6 Dec 2026: Ground drops survive quitting (systems-mechanics 3.5)

## Made
- `save/mod.rs`: `GroundDrop { stack, at }` and a `drops` field on `Snapshot`.
- `save/codec.rs`: `drop` lines (material and gear), at most `MAX_DROPS` = 64, newest kept. Unknown items are skipped
  and named in the notes. A bad position is a damaged line, as the other lines are.
- `terrane_app/src/hud/mod.rs`: `Hud::saved_drops()` (drops that are not sliding into a merge), used by the snapshot.
- `terrane_app/src/app/mod.rs`: the snapshot writes the drops; `apply_snapshot` puts them back at their ground, at the
  current wave clock, so they fall onto their hover as a new drop does.
- `docs/game/SAVES.md`: the drop line, and the planned lines now only crops, quest and collected.

## Verified (and how)
- `cargo test -p orvale_core --lib -- save catalog`: 50 passed, including four new codec tests (round trip in order,
  cap of 64 keeps the newest, unknown item skipped and named, bad position is damaged) and the v2 fixture from main.
- `cargo test -p terrane_app --lib -- a_save_keeps`: passed (the save leaves out a drop that is sliding into another).
- `cargo check -p terrane_app -p orvale_game`: builds (Linux container, after installing libasound2-dev).
- `cargo test -p terrane_core --test boundaries`: passed.

## Not verified and Next
- Not run as a game. The "quit with drops, relaunch, same places" check needs a playtest on Windows or Mac.
- The 5 minute despawn and the 64 placeholder cap from the plan: the cap is in; despawn is not changed (the HUD cap of
  256 is unchanged).
- Windows and Mac builds not run here; CI decides.

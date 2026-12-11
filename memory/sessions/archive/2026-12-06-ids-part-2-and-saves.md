# 6 Dec 2026: IDs part 2 and saves (systems-mechanics 3.7, 3.8)

## Made
- 3.7: the catalogue already had every kind (block, material, gear, stat, prefix, action, sound, prop, critter), with
  `clashes` empty and recipe and yield keys resolving. Added the test that was missing: every sound, sprite, item and
  material key resolves to its kind, bare and canonical (`catalog.rs`).
- 3.8: the codec needed no new lines. `button` lines were already on main. Added a fixture written by main's codec,
  `save/testdata/main_v2.sav`, and a test that reads it back as the same player. Documented the fixture rule and the
  lines still to come in `docs/game/SAVES.md`.

## Verified (and how)
- `cargo test -p orvale_core` passed on the branch base before changes (Linux container, debug).
- After changes: `cargo test -p orvale_core --lib -- save catalog` passed 48 tests, including the new fixture and
  catalogue tests. `cargo fmt` applied to orvale_core.

## Not verified and Next
- Not built on Windows or Mac. Not run as a game. No engine crate changed, so the boundaries guard is untouched.
- 3.8 lines that depend on other items are not written: `drop` (3.5 ground drops), `crops.txt` (4.2 crops),
  `quest` (4.5) and `collected` (4.6). Each adds its own line and a round-trip test when its feature lands.
- 3.5 (ground drops survive quit) is still open; the roadmap put it in thread C, but this thread did 3.7 and 3.8 only.

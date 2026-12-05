# Session: boundary check catches game names beyond "orvale" (4 Dec 2026)

## Made

- `crates/terrane_core/tests/boundaries.rs`: a second test, `game_names_outside_known_breaks_are_tracked_for_s2`. It checks
  the words `village`, `hearth`, `cairn`, `dwarf`, `talisman`, `marcellus` and `farcairn` in every engine file that is not
  in `KNOWN_BREAKS`.
- The current hits (11 pairs of file and word) are in `S2_TRACKED`, the S2 work list. They are not known breaks. A new pair
  fails the test. A pair that stops matching fails it too, so the list only shrinks.

## Verified

- `cargo test --release -p terrane_core --test boundaries`: both tests pass.
- `cargo fmt --all -- --check`: clean.

## Not verified

- The word list is a judgement. A game name not in it still passes. The list grows with the game.
- The two `terrane_app` hits in `KNOWN_BREAKS` files are not re-checked by the new test; they are already known breaks.

## Next

- Remove the `S2_TRACKED` pairs as the S2 stages move each file.

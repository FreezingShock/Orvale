# Session: place sound only when a block is placed

## Made
- `crates/terrane_app/src/app/input.rs` `on_place`: no longer plays the place sound on the click. A click with nothing
  in reach still sends the swing, and now it is silent.
- `crates/terrane_app/src/app/character.rs`: removed `sound_placed`, which only the click path used.
- `crates/terrane_app/src/worker.rs` tests: `a_place_with_nothing_in_reach_places_nothing`. Looking up at open air gives no
  placement, so the world sends no `Placed` and the sound (played from `frame.rs` on `Msg::Placed`) stays silent.
- Checked the break and use paths. Break plays only on `Msg::Broke`, which the worker sends only when a block was
  broken, so it is already correct. The button press and refused sounds in `character.rs` play only when a button is
  aimed at and pressed, so they were left alone.

## Verified (and how)
- `cargo test --release -p terrane_app -- edit_tests`: 9 pass, including the new test.
- `cargo fmt --all` run.
- `cargo clippy -p terrane_app`: an error at `capture.rs:388` (`FRAC_PI_2`) that is on main too, not from this change.

## Not verified
- The sound itself on the PC or Mac. The app-side call has no unit test (the app needs a window). The test covers the
  world contract the sound depends on, not the removed call. A regression of the removed call would not fail a test.

## Next
- Fix `capture.rs:388` `FRAC_PI_2` clippy error (not in scope here).

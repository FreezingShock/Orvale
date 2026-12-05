# GPU start: actionable panic messages

## Made
- `render/setup.rs`: the four GPU start-up `expect`s now say what the player should do: update the graphics driver, or which
  API Orvale needs (Vulkan, Direct3D 12 or Metal). Behaviour is unchanged: it still panics.
- `docs/STABILITY_LEDGER.md` row 6 marked partly fixed.

## Verified
- `cargo build --release -p terrane_app --no-default-features` on Linux; `cargo test --release -p terrane_app --no-default-features` passes.

## Not verified
- A run on a machine with no usable GPU was not done, so the messages were not seen.
- A GUI build (Windows release) hides panic text, and the launcher does not check the game's exit status. A player still sees
  nothing. Fixing that needs the launcher to read a start-error file or the exit code, which is a launcher change.

## Next
- Launcher: detect a game that exits during start-up and show the reason. Needs Nate's call on where the reason is written.

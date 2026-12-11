# Mac launcher: find cargo when started from Finder

## Made
- The launcher (`crates/orvale_launcher/src/process.rs`) ran `cargo`, `git` by bare name, so a Mac started from the
  Orvale.app bundle (bare PATH, no `~/.cargo/bin`) failed with "could not start cargo: No such file or directory".
- Added `tool(name)`: resolves a program to its full path from PATH, then `$CARGO_HOME/bin`, `~/.cargo/bin`,
  `/opt/homebrew/bin`, `/usr/local/bin`. Windows keeps the bare name.
- Added `child_path()`: child processes get the same search folders on PATH, so tools they start are found too.
- Used both in `run_streamed` (cargo build, git switch/pull) and `git()`.
- Unit test `cargo_is_found_with_a_bare_path`.

## Verified (and how)
- `cargo build --release -p orvale_launcher`: builds.
- `cargo test --release -p orvale_launcher`: 7 passed, including the new test (on the Mac, with PATH set to /usr/bin:/bin).
- `cargo fmt -p orvale_launcher -- --check`: clean.

## Not verified
- The Mac GUI: Update and Play from the Orvale.app bundle. Not clicked through. The update path switches the working
  tree to main, so it was not run in this checkout.
- Windows build of the launcher (the `#[cfg(windows)]` branch returns the bare name, as before, but CI has not run).

## Next
- Nathan: open Orvale.app, press Update, confirm the build starts and Play runs.

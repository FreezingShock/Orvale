# Launcher does not rebuild itself after a pull (9 Dec 2026)

## Made
- Cause: the in-app update built only `orvale_game` and then wrote target/built_head.txt. The start script (update_and_run.sh / .bat) then saw a matching stamp and a game newer than the sources, skipped the build, and started the old launcher.
- Fix: process.rs `update()` leaves out the stamp when a launcher path changed (crates/orvale_launcher, crates/orvale_core, scripts/, Cargo.toml, Cargo.lock). The script then rebuilds both programs. Unknown changes count as launcher changes.

## Verified
- cargo build -p orvale_launcher passes (debug, container).
- Read the script logic (up_to_date, stamp) on both platforms.

## Not verified
- No real pull run on a PC or Mac yet. The fix is by reading the code.
- Windows: the .bat parks the running exes before the rebuild, so the relaunched launcher can replace itself. Not run.

## Next
- A real update on the PC: change a launcher file on a branch, pull, and check the new launcher opens.

# Launcher: skip restart on game-only updates (13 Dec)
## Made
- `process::update` already worked out `launcher_changed`, but `Event::Updated` dropped it, so every update restarted the launcher. Now `Event::Updated(bool)`; the window restarts only when true. Game-only updates apply in place (label "Updated.").
## Verified
- `cargo check -p orvale_launcher` passes (Linux).
## Not verified
- Not run on PC or Mac: needs a real game-only update on the PC (window stays open, Play works, version label refreshes).
## Next
- PC run of a game-only and a launcher-changing update.

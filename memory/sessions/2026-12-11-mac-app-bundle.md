# Mac app bundle: one Orvale app (11 Dec 2026)

## Made
- `scripts/make_mac_app.sh` builds `Orvale.app` in the Orvale folder from `target/release`: the launcher and the game
  both sit in `Contents/MacOS`, with `brand/icon/orvale.icns` and an Info.plist named Orvale (bundle id `com.orvale.app`).
  Ad-hoc signed. Does nothing off macOS.
- `scripts/update_and_run.sh` runs it on a Mac before the launcher starts, and starts the copy inside the bundle. The
  launcher finds the game beside itself, so the game runs from the bundle and shares its name and icon.
- `/Orvale.app` added to `.gitignore`.

## Verified
- `sh -n` passes on both scripts. `sh scripts/make_mac_app.sh` on the Air builds the bundle; `plutil -lint` says the
  plist is OK; `codesign -v` passes; the icon file is a valid icns.

## Not verified
- The Dock and menu bar showing one "Orvale" icon: not seen on screen. Needs Nate at the Air: double-click Orvale.command,
  check the Dock shows Orvale with its icon and one icon while playing.
- Whether macOS treats the game's process as part of the Orvale app for grouping (it runs from inside the bundle).
- The launcher's close-on-play setting (default on) means only the game shows while playing.

## Next
- Nate: run Orvale.command, then report the Dock and menu bar name and icon.
- If the game still shows a second icon, add a shared bundle identity or a launch via LaunchServices.

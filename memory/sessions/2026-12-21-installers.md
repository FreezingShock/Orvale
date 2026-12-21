# Installers for Windows, Mac and Linux (21 Dec 2026)

## Made
- `tools/installer/` (build, pack, licences, test) and the Installers workflow with its "Publish to players" tick.
- `orvale_shell::install` (a packaged build works from the player's folder) and `orvale_launcher::installed` (updates).
- Launcher wording for players; the game-folder and stable-channel settings are hidden in an installed copy.
- The download page knows Linux and explains the first-open warnings. It stays on the build steps until `RELEASE` is set.
- Fixed on the way: pressing Play during the carousel's picture bake left a second hidden game running when the launcher
  closed first. `stop_for_play` now waits for it to end.

## Verified (and how)
- Linux, cloud container: install, update and world kept (`test.sh`); then the real launcher window under Xvfb: it offered
  the new version, downloaded it, closed, reopened on it and started the game. The game wrote only to the player's folder.
- `cargo test` for orvale_shell, orvale_launcher and the boundary guard.
- Windows, Mac and Linux on GitHub's machines: install, update from a pretend newer version, world kept; Windows also
  uninstalls (Installers run 50926332087).

## Not verified
- The game on a real screen from an installed copy, on any system. GitHub's machines have no graphics card.
- The pictures of the Windows and Mac installer windows: taken by the run, not looked at yet.
- The SmartScreen and Gatekeeper steps as a person sees them.
- An update downloaded from the real `players` release, which does not exist until the first publish.

## Next
- Nathan tries the installers, then runs the first publish; then set `RELEASE` in `site/js/content.js`.

## Lessons
- A Mac app installed for all users asks for a password at every update: added to `docs/pitfalls/launcher.md`.
- A pull request with a merge conflict starts no checks: added to `docs/pitfalls/prs-and-ci.md`.

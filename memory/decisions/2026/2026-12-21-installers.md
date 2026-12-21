# Installers for Windows, Mac and Linux

Status: Decided (Nathan, 21 Dec 2026)

- Orvale ships free, unsigned installers for Windows, Mac (one app for Apple Silicon and Intel) and Linux (AppImage), made
  with Velopack on GitHub's machines. Paid signing stays Nathan's call.
- One release tagged `players` holds the files, and only a hand-run "Publish to players" fills it. The automatic releases
  every 25 merges do not reach players, because passing checks do not show that a build looks right.
- An installed copy keeps worlds and settings in the player's own folder and downloads finished builds. A checkout keeps
  its `saves/` and its git updates, unchanged.
- Velopack is an optional dependency, so a checkout never compiles it.
- An installed copy that fails to update leaves Play open. The checkout rule "behind means update first" is not for players.
- The Mac installer uses the player's own `~/Applications`, so neither the install nor an update needs a password.

How it works: `docs/kb/tooling/installers.md`.

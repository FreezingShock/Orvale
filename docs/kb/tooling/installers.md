# The installers (Windows, Mac, Linux)

One release tagged `players` holds an installer for each system and the files the updater reads. Players need no Git or
Rust. A build from a checkout (Nathan's PC and Mac) is unchanged: it keeps `saves/` in the checkout and updates with git.

## Publish to players

1. Try the version you want to give out. It must be a version tag; to cut one now: Actions > Tag main > Run workflow.
2. Actions > Installers > Run workflow. Leave the version empty for the newest tag, tick **Publish to players**, run.
3. It builds and tests on GitHub's machines (never the PC), then replaces the files on the `players` release. Installed
   copies offer the new version the next time their launcher opens.

Without the tick it only builds and tests; the files are under the run's Artifacts for 14 days. A pull request that touches
the installer does the same. The addresses never change:
`https://github.com/FreezingShock/Orvale/releases/download/players/Orvale-Windows-Setup.exe` (`Orvale-Mac.pkg`,
`Orvale-Linux.AppImage`). The website reads them from `RELEASE` in `site/js/content.js`.

## How it works

| Part | Where |
| --- | --- |
| Compile, gather, pack | `tools/installer/build.sh` (`stage`, `pack`); licences by `tools/installer/licences.py` |
| Install, update, world kept, uninstall test | `tools/installer/test.sh`, with `orvale_launcher --install-check` and `--install-update` |
| Saves folder | `crates/orvale_shell/src/install.rs`: a packaged build moves into `settings::config_dir()` as it starts |
| Checking, downloading, installing | `crates/orvale_launcher/src/installed.rs`, through [Velopack](https://docs.velopack.io) |

- The `installer` feature of `orvale_launcher` turns this on, and with it the `packaged` feature of `orvale_shell` for the game. **Build both
  programs in one cargo run**, or the game misses the feature and saves into its own program folder. The Velopack
  version in `crates/orvale_launcher/Cargo.toml` and `VPK` in `build.sh` must match.
- Programs and player files are apart: Windows `%LOCALAPPDATA%\Orvale` and `%APPDATA%\Orvale`; Mac
  `~/Applications/Orvale.app` and `~/Library/Application Support/Orvale`; Linux the AppImage and `~/.config/orvale`. An update
  replaces the first and never the second. **Any new file the game writes must be a relative path or under `config_dir`,
  never beside the program.**
- The Mac package installs for one user only (`build.sh` edits its Distribution file). In the shared `/Applications` the
  app belongs to root, and the updater asks for an administrator password every time.
- A version that was tried and is still on offer shows "didn't install" with Play open, so a broken updater locks nobody out.
- To try an update before publishing, set `ORVALE_UPDATE_FEED` to a folder made by `build.sh pack`.
- An installed copy and a checkout on one computer share `settings.txt` and the one-launcher lock, and have separate worlds.

## Signing

None is paid for, so Windows shows a SmartScreen warning and a Mac needs Privacy & Security > Open Anyway. The Mac app has
the free ad hoc signature. Paid signing is Nathan's choice (costs: the installer plan in project files).

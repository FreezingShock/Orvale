# Launcher and updater

Read when you touch `orvale_launcher`, the updater or releases. Rules for every change are in `CLAUDE.md`.

## How to work here

- Code map: `docs/kb/tooling/launcher.md`. Windows behaviour needs a PC run.

## Pitfalls

- **A bare `git fetch origin main` can leave `origin/main` stale.** In a single-branch clone the launcher said up to date while 86 commits behind (#665). Fetch `+refs/heads/main:refs/remotes/origin/main`.
- **Baked launcher stills are reused while their stamp matches.** Recipe changes never reached machines that had a set. Bump `BAKE_REV` in `orvale_launcher` `panorama.rs` when the bake's look changes.
- **Untagged builds show the Cargo milestone.** A build with no tag fell back to Cargo.toml 0.2.0, which read as the current release (badge fixed in #680). Instead: Show dev plus the hash when no tag is reachable. Keep the milestone only for code that needs it.
- **Build script watched .git refs.** build.rs rerun-if on HEAD and refs made every commit relink the game: a docs-only rebuild took 3.2 s (debug, container, measured 9 Dec). Instead: Watch only files the binary embeds (data/updates.tsv). Read git state at run time. After the change a git-ref-only rebuild took 0.19 s.

- **Mac app in the shared Applications folder.** The app belonged to root, so the updater needed an administrator password and a silent update failed. Instead: Install for one user (~/Applications), as tools/installer/build.sh does.
- **Headless launcher capture.** The launcher panicked on 'libxkbcommon-x11.so could not be loaded' under Xvfb until the packages were installed, and the launcher has no capture preset. Instead: Run tools/setup_linux.sh first, then LIBGL_ALWAYS_SOFTWARE=1 xvfb-run, XDG_CONFIG_HOME pointing at a scratch folder (seeds history.tsv and notes.tsv), and xdotool mousemove then click to open a sheet, then import -window root. Seen on Linux software GL only, not on the PC.
- **Headless launcher clicks need xdotool.** Icon and sheet captures of the launcher could not be taken with import alone (no clicks). Instead: apt-get install xdotool under xvfb-run, then xdotool mousemove and click, then import -window root.

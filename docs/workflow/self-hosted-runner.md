# Self-hosted Windows runner (Nathan's PC)

Why: the Windows build runs on Nathan's PC (i7-13700, RTX 3060 Ti) instead of GitHub's machine, so PRs are tested on the
machine that matters and don't wait in GitHub's queue. The runner only builds and runs the tests. It never launches the
game, so it does not touch the GPU-check queue. Builds do use the CPU, so don't start a PC benchmark while a build runs.

What changed in `.github/workflows/ci.yml`:
- `app-windows` runs on the PC only when the repo variable `WINDOWS_SELF_HOSTED` is `true`. Otherwise it runs on GitHub's
  `windows-latest`, so the switch is safe to leave off.
- Pull requests from forks always use GitHub's machine, never the PC.
- `app-macos` no longer runs on pull requests. It runs on pushes to `main` and by hand.

## 1. Install the runner (once)

1. On GitHub: repo Settings, then Actions, then Runners, then "New self-hosted runner", then Windows x64.
   GitHub shows the download and a token. The token expires in an hour, so do step 2 straight after.
2. Make a folder outside the checkout, for example `C:\actions-runner`. Do not use `C:\dev\Orvale`.
   In PowerShell, run the commands GitHub shows, in that folder. The configure command looks like this:
   ```
   .\config.cmd --url https://github.com/FreezingShock/Orvale --token <TOKEN-FROM-GITHUB> --name nate-pc --unattended --runnergroup Default
   ```
   The labels `self-hosted`, `Windows` and `X64` are added automatically.
3. Install it as a Windows service, so it runs when the PC is on, without a window:
   ```
   .\svc.cmd install
   .\svc.cmd start
   ```
   Check with `.\svc.cmd status`. It should say running. The runner also shows Idle or Active under Settings, Actions,
   Runners.

## 2. Tools the job needs on the PC

- Rust, stable, with the MSVC toolchain. The workflow's `dtolnay/rust-toolchain` step installs it on each run, so it is
  not required in advance, but first run is slower.
- Visual Studio Build Tools with "Desktop development with C++" (the MSVC linker). Rust on Windows needs it. GitHub's
  machine has it already, so a fresh PC may fail the first build with "link.exe not found". Install the Build Tools
  from Microsoft, then re-run the job.
- Git for Windows (already on the PC).

## 3. Security (public repo)

Anyone can open a pull request from a fork, and a workflow from a fork would run on the PC. Two protections:
1. Settings, Actions, General, "Fork pull request workflows from outside collaborators": choose
   "Require approval for all external contributors".
2. `ci.yml` already sends fork pull requests to GitHub's machine, even when the variable is on.

Do not add the runner to a repo-level or organisation-level group that other repos use.

## 4. Switch it on

1. Run the `app-windows` job on the PC once, from any PR. Check that it runs on "nate-pc" in the job log.
2. Settings, Secrets and variables, Actions, Variables tab, New repository variable:
   name `WINDOWS_SELF_HOSTED`, value `true`.
3. To switch back to GitHub's machine: change the value to `false`. Nothing else needs changing.

## 5. Required checks

Settings, Rules, Rulesets, `main`: under "Require status checks to pass", remove `app-macos`. Keep `core-tests` and
`app-windows`. On GitHub `app-macos` runs on pushes to main, so a macOS break still shows on main after the merge.

## Unverified

- The runner has not been installed or run yet. Steps 1 to 4 are untested until Nathan runs them.
- Build time on the PC compared with GitHub's machine: not measured.

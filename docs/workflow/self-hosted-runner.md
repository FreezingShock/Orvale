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
   GitHub shows the download and a token. The token expires in about an hour, so do steps 2 and 3 straight after.
2. Make a folder outside the checkout, for example `C:\actions-runner`. Do not use `C:\dev\Orvale`. Unpack the zip GitHub
   gives you there.
3. In PowerShell, in that folder, run the configure command GitHub shows, with the token it gives you:
   ```
   .\config.cmd --url https://github.com/FreezingShock/Orvale --token <TOKEN-FROM-GITHUB> --name nate-pc --unattended --runnergroup Default
   ```
   Labels `self-hosted`, `Windows` and `X64` are added automatically.
4. Run the service question with the prompts, not a separate script. Run `.\config.cmd` once more if needed. The configure
   step asks whether to run the runner as a service. Answer **Y**. When it asks which account the service runs as, enter
   **your own Windows user account** (for example `natea`), not `NETWORK SERVICE`. Your account has rustup and cargo on
   its PATH (under `C:\Users\natea`). Enter the account password when Windows asks.
   If you already set it up without the service, run `.\config.cmd remove` first, then configure again.
   If your copy of the runner does have `svc.cmd`, you can also run `.\svc.cmd status` to check it. The prompt is the
   reliable route.
5. Check: the runner shows Idle under Settings, Actions, Runners. The Windows service "actions.runner.*" is Running in
   `services.msc`.

If the service can't find cargo (a job fails with `cargo: command not found`), set machine-wide variables and restart the
service: `setx /M CARGO_HOME C:\Users\natea\.cargo` and `setx /M RUSTUP_HOME C:\Users\natea\.rustup`, then add
`C:\Users\natea\.cargo\bin` to the system PATH.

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

- The runner has not been installed or run yet. The Windows service steps are untested until Nathan runs them.
- Whether the Windows runner package ships `svc.cmd`: not confirmed. The steps above use the configure prompt.
- Build time on the PC compared with GitHub's machine: not measured.

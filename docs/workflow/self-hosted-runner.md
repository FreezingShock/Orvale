# Self-hosted Windows runner (Nathan's PC)

Why: the Windows build runs on Nathan's PC (i7-13700, RTX 3060 Ti) instead of GitHub's machine, so PRs are tested on the
machine that matters and don't wait in GitHub's queue. The runner only builds and runs the tests. It never launches the
game, so it does not touch the GPU-check queue. Builds do use the CPU, so don't start a PC benchmark while a build runs.

What changed in `.github/workflows/ci.yml`:
- A `pick-runner` job checks whether runner `nate-pc` is online (REST `actions/runners`, using the repo secret
  `RUNNER_STATUS_TOKEN`). `app-windows` runs on the PC when it is online, otherwise on GitHub's `windows-latest`.
- Manual override, repo variable `WINDOWS_SELF_HOSTED`: `true` forces the PC, `false` forces GitHub's machine, unset means
  automatic. Setting it to `false` is the quick way to stop using the PC.
- Pull requests from forks always use GitHub's machine, never the PC.
- `app-macos` no longer runs on pull requests. It runs on pushes to `main` and by hand.

## 1. Set up (done by the PC thread, no clicks)

The PC coordinator thread installs the runner, sets the repo variable and edits the ruleset through `gh`. Nathan does not
click through GitHub's settings. The steps it runs, in order:

1. Download the Windows x64 runner into `C:\actions-runner` (outside `C:\dev\Orvale`) and configure it for this repo
   with a fresh registration token, labels `self-hosted,Windows,X64`, name `nate-pc`, unattended.
2. Install it as a service that runs as Nathan's own Windows account (not NETWORK SERVICE), so rustup and cargo under
   `C:\Users\natea` are on PATH. If the service can't find cargo, set `CARGO_HOME` and `RUSTUP_HOME` machine-wide and
   restart the service.
3. Remove `app-macos` from the required checks of the `main` ruleset (`gh api` on the ruleset). This must happen before
   #798 merges, or PRs wait on a check that no longer runs on them.
4. Set the repo variable `WINDOWS_SELF_HOSTED` to `true`.
5. Turn on squash auto-merge for #798 once step 3 is confirmed.

If `gh` refuses a step (a token without repo admin rights), the PC thread reports that one step, and Nathan clicks just that
one item.

## 1b. How it stays out of the way while Nathan plays

- The runner service runs at BelowNormal priority. The `app-windows` job also lowers `Runner.Worker` to BelowNormal before
  any build step, so cargo and rustc inherit it.
- On the self-hosted job, `CARGO_BUILD_JOBS=12` caps cargo at 12 of the 24 threads.
- GitHub's machine is used for fork PRs and whenever `WINDOWS_SELF_HOSTED` is not `true`.

## 2. Tools the job needs on the PC

- Rust, stable, with the MSVC toolchain. The Rust toolchain step in the workflow installs it on each run, so it is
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

## 3b. Automatic choice (no clicks after setup)

The token is a fine-grained personal access token saved as the repo secret `RUNNER_STATUS_TOKEN`. Its only permission is
repository Administration: read, for this repo. If the secret is missing, the API call fails, or the PC is off, the job uses
GitHub's machine. Known gap: if the PC goes offline after the pick, the job waits in GitHub's queue, and GitHub does not
time out queued jobs against `timeout-minutes`. Cancel it by hand, or set `WINDOWS_SELF_HOSTED` to `false`.

## 4. Switch it on (fallback, if the PC thread cannot; superseded by 3b)

1. Run the `app-windows` job on the PC once, from any PR. Check that it runs on "nate-pc" in the job log.
2. Settings, Secrets and variables, Actions, Variables tab, New repository variable:
   name `WINDOWS_SELF_HOSTED`, value `true`.
3. To switch back to GitHub's machine: change the value to `false`. Nothing else needs changing.

## 5. Required checks (fallback, if the PC thread cannot)

Settings, Rules, Rulesets, `main`: under "Require status checks to pass", remove `app-macos`. Keep `core-tests` and
`app-windows`. On GitHub `app-macos` runs on pushes to main, so a macOS break still shows on main after the merge.

## Unverified

- The runner has not been installed or run yet. The service steps are untested until the PC thread runs them.
- Whether the Windows runner package ships `svc.cmd`: not confirmed. The setup uses the configure prompt.
- BelowNormal priority and the 12-job cap: not measured against a playtest yet.
- Build time on the PC compared with GitHub's machine: not measured.

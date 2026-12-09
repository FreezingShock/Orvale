# Auto-pick the Windows runner

Status: accepted (9 Dec 2026, Nate said yes in the project thread).

- `app-windows` runs on the PC runner `nate-pc` when it is online, else on GitHub's `windows-latest`.
- The choice is made by a `pick-runner` job using the repo secret `RUNNER_STATUS_TOKEN` (fine-grained, Administration: read).
- `WINDOWS_SELF_HOSTED` stays as a manual override: `true` forces the PC, `false` forces GitHub, unset is automatic.
- Fork pull requests always use GitHub's machine.
- Known gap: a job queued for the PC that loses the PC mid-queue waits; GitHub does not time it out.

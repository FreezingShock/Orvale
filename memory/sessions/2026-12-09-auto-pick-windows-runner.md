# Session: auto-pick Windows runner (9 Dec 2026)

## Made
- `ci.yml`: new `pick-runner` job; `app-windows` and the bash/priority steps now read its output instead of the variable.
- `docs/workflow/self-hosted-runner.md`: automatic choice, override, known gap.
- Decision file: `memory/decisions/2026-12-09-auto-pick-windows-runner.md`.

## Verified (and how)
- `ci.yml` parses as YAML and the job graph is right (checked with a Python YAML load).
- Pick logic run locally with a stubbed `gh`: no token, override false, fork, online, offline, API failure, override true. All gave the expected output.

## Not verified
- Not run on GitHub. `pick-runner` and the runner API call are untested until a PR runs them.
- The PAT and the `RUNNER_STATUS_TOKEN` secret do not exist yet; until Nate adds them, every run uses GitHub's machine.
- actionlint not available here, so expression syntax is checked by reading only.

## Next
- Nate creates the token and saves it as the secret (walkthrough in thread).
- After that, one PR should show `pick-runner` output `self-hosted` in its log.

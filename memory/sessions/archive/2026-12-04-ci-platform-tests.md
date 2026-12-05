# Session: tests on Windows and macOS in CI (4 Dec 2026)

## Made

- `.github/workflows/ci.yml`: `app-windows` and `app-macos` run `cargo test --release -p orvale -p orvale_launcher --locked`
  after their build step. Platform code in those crates (the process checks, the config folder, the RAM read) runs its
  own tests on its own OS.

## Verified

- YAML parses (checked locally with PyYAML). The PR's own `app-windows` and `app-macos` jobs run the new step.
- `cargo test --release -p orvale -p orvale_launcher` passes on Linux (orvale 220 tests).

## Not verified

- Not run on Windows or macOS before this PR. The PR's jobs are the first run; a failure there is a real platform finding.
- `terrane_app` tests are left out until they are checked on Windows (they build wgpu and include headless renderer tests).

## Next

- Add `terrane_app` to the Windows and macOS test steps once its tests pass there.

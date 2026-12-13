# Session: camera feel (8 Dec 2026)

## Made
- Landing dip: a fall drops the eye by landing speed x 0.006 blocks, capped at 0.2, settling in about 0.1 s (`terrane_app/src/player.rs`, `animate` and `place_camera`).
- Head bob: the eye rises and falls by 0.035 blocks with each walking step, scaled by ground speed. Off with the setting.
- Smooth mouse look: turns ease in over about 40 ms (rate 26/s). Off by default, so raw input stays the default.
- Options > Controls: "Smooth mouse look" (off) and "Head bob and landing dip" (on). Settings `smooth_look`, `head_bob` in `orvale_core/src/settings.rs`.

## Verified (and how)
- `cargo fmt --all -- --check` clean.
- `cargo check --release -p orvale_game -p orvale_launcher --locked` compiles (ALSA installed in the cloud box).
- `cargo test --release -p orvale_core -p orvale_game --locked`: all pass (569 in orvale_core).
- `cargo test --release -p terrane_app --no-default-features`: 247 pass, 5 ignored.
- Options page captured headless with `TERRANE_CAPTURE=preset:options_controls` under xvfb-run: both toggles show with the right defaults.

## Not verified
- Not seen moving in the game. Head bob, the landing dip and smooth look need a PC check.
- Not tuned by feel: the bob height, dip size and look rate are first guesses.

## Next
- Item 2 of docs/audits/AUDIT_2026-12-08-feel.md: a debris puff when a block breaks.

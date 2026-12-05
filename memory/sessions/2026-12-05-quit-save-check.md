# Quit save: checked, no code change

## Made
- Read the quit and seed-change save paths on main. `App::shutdown()` (`app/mod.rs`) calls `save_world_now()` and waits up to
  10 s for the result before it sends `Cmd::Quit`. A failed first save refuses the quit and shows a notice. A second quit
  closes anyway, with a notice that edits are lost. `set_seed()` saves before it changes seed.
- So the audit's P1 (a failed save on quit is dropped) is already handled. Only the worker's own second save on `Quit` discards its
  error, and that save runs after a successful one.
- Updated `docs/STABILITY_LEDGER.md` row 3 to match.

## Verified
- Code read only, against `origin/main` at d33c991 (#290 merged). No build needed for a docs-only change.

## Not verified
- No game run of the quit-refusal path. The notice text was read, not seen.

## Next
- GPU-start panic (`render/setup.rs`, ledger row 6) waits for #277, which is still open.

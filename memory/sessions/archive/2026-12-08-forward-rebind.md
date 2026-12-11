# Fix Forward key rebinding (8 Dec 2026)

Branch: claude/project-thread-exe2ea. Thread: "Fix Forward key rebinding".

## Made
- Cause: the test, not the game. `keybinds_rebind_check.input` clicked the Walk forward row at y 601 (1280x720).
  At that size the row sits below the fold of the Controls list, and y 601 is the Search box. So the Ctrl+P
  and KeyD binds were typed into search, and Walk forward stayed on W. Reset and Unbind clicks were also off.
- Script now drags the Controls list scrollbar so the Walk forward row shows (bind at 731,226; Reset at 866,226;
  Unbind at 940,238), and waits 30 frames before each click. Headless clicks need the hover frame first.
- Unbind on the Walk forward row answers at y 238 but not at 226 under the headless renderer. Walk left's Unbind
  works at its centre. Not explained; not changed in the game (possible hit-area offset, to check on a GPU).
- Regression unit test `rebound_and_unbound_forward_walk_on_their_own_key` in `terrane_app` keys tests:
  W stops walking after Forward is Ctrl+P; Ctrl+P walks; `none` walks nothing.
- No change to game code: the rebind path (`rebind`, `apply_settings`, `Map::from_settings`) behaved correctly.

## Verified (and how)
- Headless Linux, Xvfb 1280x800 with lavapipe, release build of `orvale_game` (bin `terrane_app`):
  `keybinds_rebind_check.input` exits 0 with all 11 checks PASS. Settings went to the sandbox, not Nate's PC.
- Probe runs: Unbind on Walk left works; direct Unbind on Walk forward at y 226 fails, at y 238 passes.
- `cargo test --release -p terrane_app keys`: 17 passed (includes the new test).
- `cargo test --release -p terrane_core`: passed.
- `cargo fmt --all -- --check`: clean.

## Not verified
- The Windows PC GPU check. It runs after merge; it should now pass `keybinds_rebind_check` if the script is the only cause.
- The Unbind hit-area offset at y 226 on a real GPU or on the Mac.

## Next
- After merge, check the PC GPU check result for `keybinds_rebind_check`.
- Look at the Unbind button's hit rect vs its painted face on the Walk forward row (the hover lift may move the face).

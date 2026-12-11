# 7 Dec 2026: Keybinds overhaul

## Made
- Controls tab rebuilt: sections, a search bar (name, bind or section), one row per bind with its key button, Reset
  and Unbind; clashes in red with a tooltip; Reset all. Decision: `memory/decisions/2026/2026-12-07-keybind-chords-and-clashes.md`.
- Binds: Ctrl, Alt and Shift combos; mouse buttons (left, right, middle, mouse 4, mouse 5); unbind. Break and place
  can use any mouse button. Hotbar slots 1 to 9, previous and next hotbar slot, open Pack, drop, mode switcher,
  Hearthbook, buttons pin, time panel, chat, chat with a command, camera view, F3 info, vsync, new seed, seed prompt.
- Migration: old `key_*` lines read as before. No migration step is needed; missing lines take the defaults.
- Input: `on_key` and `on_mouse` read the map. Chat opens by physical key (T and /), not by typed text.
- TERRANE_INPUT: `expect bind <file name> <text>` check; script `docs/workflow/input-scripts/keybinds_rebind_check.input`.
- Shots in `/mnt/project-files/keybinds/` (controls_default, forward_ctrl_p, forward_clash_d, forward_reset,
  forward_unbound, pack_shift_e, preset_options_controls, report.txt).

## Verified (and how)
- `cargo test -p terrane_core`, `-p orvale_core`, `-p terrane_app --lib`: all pass (180, 387, 198). The boundary
  guard passes after moving the bind lookup into `keys.rs`.
- `cargo fmt --all -- --check`: clean.
- `TERRANE_INPUT=docs/workflow/input-scripts/keybinds_rebind_check.input ... xvfb-run target/release/terrane_app 7`:
  11 of 11 checks pass. It rebinds Walk forward to Ctrl+P, to a clash with Walk right (D), resets it, unbinds it, and
  then checks that Shift+E opens the Pack, a digit selects its slot and Ctrl+digit does nothing.
- Looked at the screenshots: clash reads red (label and button), Reset is greyed when the bind is the default.

## Not verified
- Not run on the PC or the Mac (GPU and window focus). Mouse-button binds are not in the script (only keys are).
- Not tested: Ctrl with the pointer over the world for break and place; the search box has no script (typing is not
  supported by the harness), so the filter is unit-checked only by reading, not by a run.
- Per-slot inventory binds (one key per Pack slot) are not built. Hotbar slots 1 to 9 are. The Pack needs its own
  keyboard focus model first.
- The Hearthbook and Pack hints on the HUD buttons now show the bound key. Not checked on screen.

## Next
- Per-slot Pack binds: a bound digit while hovering a Pack slot moves it to that hotbar slot.
- Search box script (needs typing in the harness).
- Mouse-button bind in the script.

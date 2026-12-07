# Session: Hearthbook gray overlay on open (7 Dec 2026)

## Made
- Added `docs/workflow/input-scripts/hearthbook_gray_open.input`: from play, M opens the book, shots at 30, 120 and 320 ms and settled, M closes, E opens gear, M swaps to the book. Expects the Pack open and the menu closed.
- No game code changed. The root cause is not yet confirmed (see Not verified).

## Findings (from reading code, `origin/main` 0a95ede)
- Opening from play (M or E with the Pack shut) calls `Hud::show_pack`. It starts the Pack's open tween from 0 and poses the book at once. Opening from inventory (M with the Pack already open) only swaps the book in.
- The Pack's glass is one scrim (`liquid::scrim`, the whole frame) plus the sheet. The layer opacity fades only the tint and size of a glass panel (`menu/liquid.rs` `set_layer` doc: "the blur itself cannot be faded from the menu side"). So on open from play the world blur is at full strength on the first frame while the panel is still ~40% visible. That blurred, dimmed world behind a faint book is the likely "gray over it".
- The same blur-first path runs for E from play, but the symptom was reported on M.
- `hud/pack.rs` `well()` fills the wells with SHADE at 0.34 alpha. The gear and book wells are drawn at a 0.25 minimum alpha, so both wells show as gray boxes while the swap moves.

## Verified (and how)
- Release build of `orvale_game` and `orvale_launcher` on this branch, Linux, after installing libasound2-dev and xvfb.
- Headless run of the new script (xvfb, software renderer, about 4 to 7 fps): the first frame after M shows the sheet at about 40% and the world already blurred. Settled state after M and after E then M is clean: no stuck gray, all checks pass (`expect pack open`, `expect menu closed`).
- Existing `hearthbook_rapid_toggle.input` runs to the end on this build, and the pack states after each click are as expected. Its shots were not viewed.

## Not verified
- A stuck gray state. Headless did not reproduce one, so the cause in Nate's report is not confirmed.
- The GPU look of the blur fade. Software rendering can show the frames, not GPU-only timing.
- Nate's PC at 60 fps. The fade is about 0.4 s there.

## Next
- Decide how the blur should fade on open: (a) fade the blur with the Pack's opacity in `terrane_ui/src/glass.rs` and `glass.wgsl` (shader change, PC check needed), or (b) hold the glass until the panel is near full opacity. Needs Nate's pick.
- Ask Nate for a PC clip or a note of the frame where the gray shows (first frame, or it stays).

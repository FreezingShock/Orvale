# Session: Hearthbook gray overlay on open (7 Dec 2026)

## Made
- Repro: `docs/workflow/input-scripts/hearthbook_gray_open.input` (from play, M opens the book, shots at 30, 120 and 320 ms and settled, M closes, E opens gear, M swaps to the book).
- Fix (Nate chose "Fade the blur too"): the glass blur now fades with the layer opacity. `glass::Panel` has a `fade` (0 to 1) that the instance carries to the shader (`@location(4)`). `glass.wgsl` multiplies the premultiplied panel output by it, so the blur fades with the tint. `menu/liquid.rs` `in_layer` sets `fade *= opacity`, so every page layer (Pack open and close, pause-family morphs) fades its blur.
- Root cause (from code): opening from play starts the Pack's open tween at 0 and poses the book at once. The glass layer fades only the tint, so the world blur was at full strength on the first frame while the panel was about 40% visible.

## Verified (and how)
- `tools/quiet.sh build-game`: `orvale_game` and `orvale_launcher` build on Linux. Warnings are the existing ones, none in the changed files.
- `cargo fmt --all -- --check`: clean.
- `cargo test --release -p terrane_ui`: 18 pass.
- Headless repro (xvfb, software renderer, about 5 to 6 fps). At 30 ms after M the panel is faint and the world is sharp, so the blur fades in with it (before the fix the world was already blurred). Settled state matches the pre-fix settled state. Script checks pass: `expect pack open`, `expect menu closed`.
- `cargo test --release -p terrane_app`: 224 pass, 1 fails: `hud::pack::tests::the_pack_clears_the_hotbar_at_common_sizes` (1280x720 panel ends at 674, hotbar starts at 644). It fails the same way on the base commit 0a95ede (checked by stash), so it is not from this change. It belongs to the Pack layout, which the stats thread is editing.

## Not verified
- terrane_core tests were not run in this session. No file in terrane_core changed.
- The GPU look of the fade. The software renderer shows the frames, not the GPU's timing or the glass shader on real hardware.
- Menu morphs: pause-family page changes now fade their blur too. Check on the PC that two overlapping pages do not dim the world too much mid-change.
- Nate's PC at 60 fps.

## Next
- PC check after merge: open the Hearthbook from play and from inventory, close it, and open the pause menu and flip pages. Look for the blur fading with the panel and for no dimming during page changes.
- Pack hotbar layout test (above) belongs to the Pack/stats owner.

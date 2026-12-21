# 13 Dec 2026: HUD pass stall on seed switch (sub-span timers)

## Made
- `TERRANE_AB_UI_TIMING=1` now also prints `ui spike <piece>: <ms>` for any single HUD-pass piece over 8 ms.
- `chat_frame` times its pieces: `p pre` (mode lines, readout sample), `p map pump`, `p chat`, `p toast`,
  `p biome card`, `p sidebar`, `p block info`, `p tier card`, `p readout`, `p sky ui`, `p crowd`, `p signs`,
  `p closure` (all egui code), next to the existing `hud run` (closure + egui end pass + tessellate) and `hud show`.
  `hud run` minus `p closure` is egui's own end pass and tessellation (font atlas work lands there).

## Verified (and how)
- PC long play 5 (d689fbd8): span_chat_max is 20-40 ms in nearly every 3 s window, even idle ones, and 100-190 ms
  in the windows right after each seed switch (t=75, 195-198, 318, 439 s). So the switch makes a standing cost worse;
  it is not a one-off.
- Headless lavapipe, 4 cores: seed_switch_twice and the full long_play_audit with timers on. Worst span_chat_max
  21.5 ms; no piece over 20 ms. Not reproduced on the software renderer.

## Not verified
- Which piece takes the 188 ms on the PC. Suspects: egui end pass / font atlas (would show as `hud run` far above
  `p closure`), allocator contention with 16+ mesh threads during the reload (would spread over all pieces).

## Next
- PC: long_play_audit with `TERRANE_AB_UI_TIMING=1`, grep `ui spike`. Fix the named piece; bench before and after.

# 13 Dec 2026: split `hud run` into egui's own steps

## Made
- `terrane_ui::Ui::run` times its steps (`RunTimes`: input, closure, pass, platform, sense, tessellate; `Ui::times()`).
- With `TERRANE_AB_UI_TIMING=1` the app records them as `run input`, `run pass`, `run platform`, `run sense`,
  `run tessellate` (means and `ui spike` lines over 8 ms).

## Verified (and how)
- PC long play on 4601c7bf (hud-pc-6.zip): worst `hud run` 447 ms vs `p closure` 134 ms; 300/79, 184/10. So most of
  each stall is outside the closure.
- Headless seed_switch_twice: lines print. `run input` (take_egui_input) spiked to 23 ms once on lavapipe.

## Not verified
- Which step holds the PC's 100-300 ms. If every step spikes together, it is main-thread preemption, not egui.

## Next
- PC long play with TERRANE_AB_UI_TIMING=1; grep `ui spike run`.

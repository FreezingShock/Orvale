# Button tooltip and stats sidebar (button hub v2, parts 2 and 3)

Plan: `docs/plans/button-hub-v2.md`. Parts 2 and 3 went in one PR: they share the same file and data module.

## Made
- `orvale::buttons::sidebar`: tooltip data (`tip`), affordable presses, tier badges, drain time, press-rate bins.
- Tooltip on aiming at a shrine (0.15 s delay, 0.12 s fade), right of the crosshair, flips left near the edge.
- Left glass sidebar replacing the old right-side Stats panel: stat chain with ghost deltas and rolling numbers,
  next press, skills with eased XP bars, tier badges and level-up flash, attributes, this visit + 30 s sparkline.
- Slides in on the pad (0.25 s ease-out), out 1.5 s after leaving (0.18 s); K pins (fixed key, not rebindable yet).
- F3 coexistence contract: sidebar top = egui temp `hud.top_left_bottom` + 12 px. The F3 thread must write it.
- Capture presets `button_tooltip`, `button_sidebar`.

## Verified
- `cargo test -p orvale --lib` (320 pass, 5 new sidebar tests), `terrane_app` tests, boundaries.
- Headless captures at 1600 x 900 (UI scale makes it 1280 x 720 logical): tooltip and sidebar read correctly.

## Not verified
- Real GPU, glass blur on a real GPU, the slide animation in motion, F3 overlap (F3 is still top right on main).
- Level-up toast from the plan not added (row flash only). K is not in the key binding list.

## Next
- F3 thread: write `hud.top_left_bottom`. Add K to `KEY_ACTIONS` with the Options key list.

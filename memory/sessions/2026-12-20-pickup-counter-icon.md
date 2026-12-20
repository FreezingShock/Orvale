# Pickup counter: item icon and colour (20 Dec 2026)

## Made
- Nate picked option C of the mockup sheet (`/mnt/project-files/pickup-counter/`), without the timer line.
- The "+N Name" counter beside the crosshair now shows "+N [icon]": the item's baked icon replaces its name, the number takes the item's glow colour (lifted 25% toward cream so dark items read on the sky), the number rolls up over 0.16 s (`Gain::prev`, `Gain::shown`, `ROLL` in `crop_fx.rs`; a gain mid-roll starts from the number on screen), and the icon hops 4 px and swells on every gain with a hard shadow.
- `hud/gain_feed.rs` stays game-free: it paints a `TextureHandle` it is handed. The caller (`chat_keys.rs`) bakes the icon with `hud::model::texture`.
- New unit test `the_number_rolls_up_and_never_steps_back`.

## Verified
- `cargo build --release -p orvale_game`, `cargo test -p orvale_core crop_fx` (6 passed), boundary guard (2 passed), `cargo fmt --check`.

## Not verified
- Never seen running. The `crop_sweep.input` capture on lavapipe ran at about 850 ms per frame, `wait_settled` timed out and the script cut nothing. Needs the PC GPU check (crop_sweep.input) to see the counter.
- Icon size (1.35 x text size) and tint lift (0.25) are my picks from the mockup.

## Next
- Look at the PC capture; tune icon size, hop and tint lift. Nate's optional extras from the mockup, not built: milestone flash at 10/25/50/100 (F) and icon flying into the hotbar slot (E).

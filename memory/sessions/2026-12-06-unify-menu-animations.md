# 6 Dec 2026: Unify menu and panel open animations

## Made
- `crates/terrane_ui/src/motion.rs` (new): shared durations, easings, `Tween`, `stagger`, `spring`. 12 unit tests.
- Hearthbook (`orvale_game/src/menu/mod.rs`, `hub.rs`): open, close, page slide and Hearth Level ring moved from `Instant`s to
  `Tween`s stepped in `Menu::step_motion`. Close now reverses the open from its current place.
- Pause morph (`menu/morph.rs`): uses `motion::spring` instead of its own integrator (same constants).
- Title intro (`menu/title.rs`): local ease replaced by `motion::out_cubic`.
- F3 panel (`hud/fps.rs`): reveal is a `Tween` (open 0.5 s, close 0.24 s). Readout (`hud/readout.rs`) uses `motion::stagger` and
  `motion::out_cubic`; its local copies are gone.
- Pack (`hud/pack.rs`, `hud/mod.rs`, `app/input.rs`, `app/frame.rs`): new `Hud::pack_motion` and `Hud::set_pack_open`. The Pack
  rises 28 px, fades through its glass layer and its painter, and its bag rows come in one after another. It is drawn while the
  motion runs. Hit-testing follows the drawn rows.
- Mode switcher (`app/switcher.rs`): open amount is a `Tween`; picker eases with `motion::smooth` (same curve as before).
- Craft window (`hud/craft.rs`): slide is a `Tween` with `out_cubic` (same look as the cubic before).

## Verified (how)
- `cargo test -p terrane_ui` 12 pass; `cargo test -p orvale_game` 9 pass; `cargo test -p terrane_app` 163 pass, 3 ignored;
  `cargo test -p terrane_core --test boundaries` 2 pass (after removing a game word from the new module's doc comment).
- `cargo fmt --all -- --check` clean.
- Headless capture on this Linux box (Xvfb + Mesa lavapipe software Vulkan, debug build): `hub`, `hub+open50`, `hud_pack`
  render. Read the images: Hearthbook at 50% open is sized and placed correctly; the settled Pack sits where it did before.

## Not verified
- The motion itself. Captures hold poses, so no frame sequence of an open or close was seen. Timings are from the code and
  the unit tests, not from watching the screen.
- Feel on Nathan's PC, and the Windows and Mac builds (CI runs them).
- Closing the Pack is still clickable for its 0.16 s close. Dragging is dropped when the Pack closes, as before.
- The craft window closes at once with the Pack; it has no close motion yet.
- Hover and tooltip fades still use egui time (`ctx.data`) in `hub.rs`, not a `Tween`.

## Next
- Nathan checks the feel on the PC: Pack rise, bag row stagger, F3 close length, Hearthbook close.
- If the Pack's rise reads too slow or too fast, change `PACK_RISE`, `ROW_RISE` in `hud/pack.rs`, not the shared `BASE`.
- Convert hover and tooltip fades to `Tween` (`hub.rs` `tooltip`, `hover`) and give the craft window a close motion.

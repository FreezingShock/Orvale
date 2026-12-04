# Menus and launcher: stepped depth (3 Dec 2026)

## Made
- `crates/orvale/src/theme.rs`: tokens `SHADE`, `HAZE_HI`, `PANEL_HI`; depth constants `SHADOW_STEP`, `PANEL_SHADOW`,
  `LIFT`, `TOP_LIGHT_H`, `UNDER_SHADE_H`. Test: `SHADE` is darker than `NIGHT`.
- `crates/terrane_app/src/menu/look.rs`: `logo_mark` (logo slot), `panel_shapes`, `panel_box`, `panel_frame`, `bevel`,
  `shadowed_text`.
- `menu/widgets.rs`: buttons with a stepped shadow, hover lift and a bevel; toggles and sliders in carved tracks with a
  shadowed knob; raised tabs. Primary hover is `GLOW`.
- `menu/title.rs`: wordmark with a hard shadow, ember rule, the three buttons on a framed panel.
- `menu/pause.rs`: panel on `panel_frame`; carved seed field.
- `menu/options.rs`: stone page under the content, with a 28 px inset; header uses the logo slot.
- `crates/orvale_launcher/src/ui.rs`: `logo_mark`, flat-band `sunset`, `raised_frame` (blur-0 shadow), `inner_frame`,
  round button with shadow, rim and lit arc.
- `crates/orvale_launcher/src/main.rs`: sunset behind the top, raised cards and sheets, `STROKE` control outlines,
  every text 14 px or more.
- `docs/game/ORVALE_LOOK.md`: a "Depth and menus" section. `PITFALLS.md`: the reserved-slot panel that did not draw.

- Logo (Nate's placement, relayed 3 Dec): `theme::CAIRN_DETAILED` now uses the MARK16 geometry from PR #106. The pause
  menu and launcher header use the horizontal lockup; the title keeps the stacked lockup.

- Icons: `orvale::icon` (raw 256 px RGBA made from `brand/icon/png/orvale-icon-256.png`) is the window icon of the
  launcher and the game. `build.rs` in both crates embeds `brand/icon/orvale.ico` on Windows through `winres` 0.1.12
  (a `cfg(windows)` build dependency; Cargo.lock updated). The launcher header uses the detailed 16-grid mark.

## Verified
- `cargo test --release -p orvale` (85 passed), `cargo test --release -p terrane_core` (45 passed).
- `cargo build --release -p terrane_app -p orvale_launcher` builds. `cargo fmt --all` clean.
- Capture presets run under Xvfb with lavapipe: `title`, `pause_menu`, `seed`, `options`, `options_controls`,
  `gallery`, `gallery_sliders`. Each was viewed. The title panel bug was found and fixed by this check.
- Launcher main screen and Settings sheet captured under Xvfb (xdotool opened the sheet).
- Window icon: `_NET_WM_ICON` is set on the launcher window (xprop under Xvfb). Not seen in a taskbar.
- Windows exe icon: not built here (no Windows target). It needs `rc.exe`, which the Windows CI runner has.

## Not verified
- On the PC GPU, Windows or macOS. CI builds both; nothing here was seen on those.
- The launcher is not a capture preset (it is a separate window). The screenshots came from Xvfb.
- The Windows exe icon has not been built on Windows; CI's app-windows job is the first real check.
- Whether the sunset and the depth read well on a real display and at the PC's scaling.

## Next
- The outlined wordmark SVG is not drawn in-game; the menus use live Marcellus text. Decide whether to keep that or rasterise the outlines.
- Decide whether the title keeps any ridge silhouettes once Nate has seen it.

# Pause menu morph and themed chips

## Made
- `terrane_app::menu::morph`: a spring-driven morph for the pause family (Pause, Options, Seed, Time, Season). Each page is a layer with an opacity that a spring drives toward 1 or 0. A change retargets a page from its current value and velocity, so a fast reversal carries on instead of restarting. Pages are drawn bottom to top, newest on top.
- `menu::liquid`: `set_layer`, `clear_layer`, `layer`. Glass panels fade their tint and scale about the screen centre inside a layer. Scrims are not scaled.
- `menu::pause::show` replaces `pause::show`/`pause::seed`. Draws the backdrop once, then each morph layer. Seed, Time and Season open from the pause chips (the chips are now clickable).
- Chips: 48 px tall (was 40), 28 px side padding. Each is one colour family: seed in dusk, time of day in period colours (Morning, Noon, Afternoon, Evening, Night, Midnight), season in season colours. The orange divider under the chips is gone.
- Time and Season pickers: chips in their colours, current choice underlined, and a note that the choice is not applied yet. Both use the stub values `Evening` and `Autumn` until the sky clock lands.
- Options is now a morph layer (`options::page`), not a full-screen panel of its own, so it fades and grows in and out with the pause panel.
- Title tagline: a dark halo around the words, so the pale text reads against the bright sky (coordinator note from the PC capture).
- Capture: presets `time` and `season`; `TERRANE_MORPH_AT=<seconds>` holds the change from Pause to the preset's page at that point, for a mid-transition frame.

## Verified
- `cargo build -p terrane_app` on Linux: builds. Only warnings are the two pre-existing dead constants (`S_PATCH` in `orvale`, `PLACE_BLOCK` in `terrane_app/src/worker.rs`), not touched here.
- `cargo test -p terrane_app`: 71 pass. New tests in `menu::morph`: a new page fades in and settles alone, a reversal carries on from the current value, 5000 random rapid go/step operations stay valid (layers bounded, one current page, no runaway spring), a 5-second frame is split and stays stable, leaving every page empties the morph.
- Headless captures under Xvfb (`DISPLAY=:96`, `TERRANE_CAPTURE=preset:...`): `seed` and `options` mid-transition (`TERRANE_MORPH_AT=0.12`), `pause_menu`, `time`, `season`, `title`. Looked at each one. Captured frames are in `/mnt/project-files/ui/pause-morph/`.

## Not verified
- Windows and macOS: not built here. Linux only. CI checks both.
- Motion itself: captures show single frames, not the animation. The spring constants (stiffness 170, damping 22) are untuned by eye.
- The PC GPU: lavapipe is software Vulkan. Glass look and the blur under a fading panel need a look on the PC.
- Glass blur cannot be faded from the menu side. A glass panel that is fading loses its tint and size, and keeps a faint blur until it is gone. Visible as a ghost panel at mid-fade.
- Glass draws under all egui text, so a leaving page's text sits over the entering page's glass for the length of the fade.
- Options is a fixed-size page, so switching tabs does not change its size and nothing tweens there. The size tween is on open and close only (the 96% to 100% scale).
- The hub (M) and the title screen are not in the morph. Opening Options from them is still a cut on the hub and title side.
- Time and Season are not applied to the sky. The chips show stub values until PR #140 lands, then `orvale::seasons` should replace `STUB_TIME` and `STUB_SEASON`.

## Next
- Title menu transitions: move the title's own pages (main, options, seed, versions) onto the same morph.
- When the sky clock lands: pass the real period and season names through `menu.rs` into `pause::show`.

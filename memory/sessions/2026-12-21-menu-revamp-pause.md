# Menu revamp, part 1: the pause menu and the shared motion

## Made
- Audit of 27 menu screens at 1280x720 and 1920x1080. Fixed here: pause. Found for later parts: the title panel runs off
  the bottom at 720p, the Performance tab's frame cap row pushes every switch below it off the panel, the Updates list
  draws its glass past the panel, option choices do not line up on the right, the gallery capture panics in egui.
- New pause page: Resume, Options and Hearthbook, a sky picker (time, season, weather), Back to Title and Quit, and icons
  for the seed, updates and credits. Time and season went from 2 clicks and 2 page changes to 1 click and none.
- Page changes: spring 170/22 to 420/37. New page readable (90%) 279 ms to 200 ms, at rest 654 ms to 342 ms.
- A closed menu's glass fades over 160 ms (it cut out in one frame). Control returns at once.
- An open menu draws at the monitor's rate for 0.9 s after any input. It was held to 60 a second even while moving; it
  still drops to 60 at rest.
- Darker sheets and stone buttons. Contrast over a bright world: button label 3.06 to 4.99, body text 5.25 to 7.08,
  caption text 3.07 to 4.14.
- Script checks `expect weather` and `expect time`.

## Verified (and how)
- Captures at both sizes, looked at. `pause_sky`, `pause_icon_buttons`, `options_search_recipe` pass headless (lavapipe).
- Timings are worked out by stepping the spring and crossfade at 240 Hz, not measured on a screen.
- Contrast is measured from the capture's pixels (WCAG formula).

## Not verified
- Frame times and the feel of the motion on a real GPU. The full-rate rule on a monitor over 60 Hz.

## Next
- Part 2: title, options, worlds, updates, credits. Part 3: Pack, Hearthbook, block menus.
- `cargo clippy -p terrane_core -D warnings` fails on `terrain.rs` `land_biome` (8 arguments) on `main` too; not touched here.

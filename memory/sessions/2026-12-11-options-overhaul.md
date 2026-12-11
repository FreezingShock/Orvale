# 2026-12-11 Options overhaul (part 1)

## Made
Options page rebuilt around a `Def` table: icons on tabs, Performance tab, preset row, group headings, tips on hover, inline search, bind rows that no longer run under their buttons. New settings and `perf_env`.
## Verified (and how)
`cargo test` for `menu::options` (3) and `perf_env`; headless lavapipe captures of every tab and `find_sky`, `find_minimap`, `find_jump` (viewed).
## Not verified
Real GPU, Mac, the settings applied at launch in a real run, hover tips, slider drag with the new label inset.
## Next
Pause, time, season and seed pages; icon buttons that expand; menu transitions.

## Part 2 (pause menus), same branch
Made: pause chips as three equal columns with captions (SEED, TIME OF DAY, SEASON) and darker fills; time and season pickers as equal two-column grids with a "Now:" line; seed page with a carved field, a dice button and a live hint; bottom icon buttons (Updates, Credits) grow on hover to show their label inside and push the next one over (`icons::icon_button_label`); pages rise a few points as they come in. Lesson: never call `resp.has_focus()` inside `ctx.data_mut` (egui deadlock; found with gdb).
Verified: lavapipe captures `pause`, `pause+hover`, `time`, `season`, `seed` (viewed). Not verified: real hover feel, transitions in motion, GPU.

## Part 3 (Hearthbook entry)
Made: Options from the Hearthbook opens straight to Options (no pause page first) and Back or Esc returns to the Hearthbook (`Menu::from_book`, `want_book` turned into `Act::OpenBook`). Script `book_options_roundtrip.input` passes on lavapipe (4 expects). Not verified: the feel of the fade, real GPU. Lesson: `escape()` returning true makes the app resume the game at once, so a return to another screen must be an Act from the next menu frame.

## Part 4 (search bar look)
Search bar restyled to the seed field's bevelled chamfered well: search glyph, centred text, Ctrl F key pill while empty, ember edge on focus (search.rs). 1920x1080 lavapipe captures viewed. Not on a real GPU.

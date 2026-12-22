# Menus, the egui layer and liquid glass

## Purpose

Draw every menu (title, pause, options, seed prompt, the hub, the versions cards, the gallery)
over the world, in one of two looks: stone (the default) or liquid glass (blurred panels). The menus are egui code. The
window owns drawing; the game owns what the menus say and what they ask for.

## Key files and entry points

Engine (`crates/terrane_ui/src/`):
- `lib.rs`: `Ui` (the egui context and its wgpu renderer, `new`, `ctx`, `on_event`, `forget_pointer`, `run(window, f)`,
  `paint(...)` into the frame's encoder after the world). `Under` (a second egui pass for the layer under the glass, such
  as the hotbar while the Pack is open: `new`, `run`, `clear`, `paint`).
- `reveal.rs` (`terrane_ui`): the one reveal rule for every menu element and text line (`Beat`, `Cascade`, `element`,
  `words`). Decision: `memory/decisions/2026/2026-12-06-menu-reveals.md`.
- `glass.rs` (about 460 lines): `Panel` (rounded rectangle, tint, rim, sheen), `Glass` (`new`, `draw`). Draw order, per
  its module doc: copy the frame, blur it, bend the blur at each panel's rounded rim (refraction), tint, then add a rim line
  and a moving sheen. The app says where the panels are; nothing here knows the game.

App (`crates/terrane_app/src/menu/`):
- `look.rs`: the menu look: colours and type from `orvale_core::theme`, the backdrop, the cairn mark.
- `plate.rs`: the plate style: sharp bevelled corners, serif type, a lined border inside each panel, a gold bar on the
  chosen row (the second style; see `docs/game/PLATE_STYLE.md`). `plate::panel` is shared with the FPS plate and the
  season pill.
- `widgets.rs`: stone buttons, toggles, sliders, tabs, headings. Each is painted here, so one shape language.
- `liquid.rs`: the liquid-glass theme. Switched on by `TERRANE_MENU_THEME=glass` or a `+glass` capture suffix. `glass_ok`
  in `MenuIo` says whether the GPU can draw it; without it the menus fall back to stone.
- `mod.rs`: the shared drawing, not the menus themselves.

Game (`crates/orvale_game/src/menu/`):
- `mod.rs`: `Menu`, `Preset`, and `show(ctx, menu, settings, seed) -> Vec<Act>`. The pages and the flow between them.
- `crates/terrane_ui/src/motion.rs` (the shared motion system, pure maths, no egui): the durations (`FAST`, `BASE`, `SLOW`,
  `CLOSE`, `STAGGER`), the easings (`out_cubic`, `in_cubic`, `out_back`, `smooth`), `Tween` (plays forward or back from
  where it is; `linear` progress is eased by the caller), `stagger`, and `spring`. Every open, close, slide and reveal in
  the menus and HUD uses it. Decision: `memory/decisions/2026/2026-12-06-one-motion-system.md`.
- `morph.rs`: `Morph` and `Layer`. For the pause-family pages, each page is a layer whose opacity and scale `motion::spring` drives
  toward shown or hidden. A page that is already fading is retargeted, so presses never restart it. `go`, `leave_all`, `step(dt)`, `layers`,
  `settled`.
- `pause.rs`: pause (Esc) and the seed prompt. `sky_rows.rs`: the pause page's sky picker (time, season, weather; icons in `sky_glyphs.rs`), which acts at once and lifts the blur while in use. `title.rs`: the title screen with its live
  panorama. `options.rs`: tabs (Graphics, Sound, Controls, Interface) and their rows; each row is `Rows::row(ui, label, ..)`, and `SETTINGS` plus the binds feed the search (a test keeps the two in step). `search.rs`: the shared search (bar, ranked list with gold matches, `Provider` hook so another menu such as the recipe viewer can add hits; `Menu::pending_jump` carries a hit the options page does not own). Ctrl+F focuses the bar, Enter jumps, Esc clears first. Capture presets: `options+find_<words>`, `options+jump_<label>`. `versions.rs`: one card per release
  from `orvale_core::changelog`. `gallery.rs`: every control state on one page, for captures. `book.rs`: the
  Hearthbook, drawn inside the Pack (see `app/hearthbook.md`).
- `crates/orvale_game/src/lib.rs` and `main.rs`: the game binary, which implements `Game` (`crates/terrane_app/src/game.rs`).

## Data flow

Per frame: the window calls `Game::frame(ctx, MenuIo)` inside `Ui::run`. The menus draw egui widgets and return `Act`s.
Glass menus: `Game::panels()` gives the panels of the last frame; `Glass::draw` blurs the world behind them, then
egui paints the content. The window acts on the `Act`s (seed, time, season, save, quit, resume).

## Invariants and gotchas

- Both looks must stay usable. Stone is the default; glass is a switchable prototype (decision 2026-11-30, Temporary).
- Option rows put the label and choices on one line, active in gold, hover in a lighter gold, the rest gray (Nate's
  instruction, 3 Dec). Choices sit against the right edge and wrap under the label when they do not fit. Button hover is two orange lines that grow outward (4 Dec). Check these against the presets.
- Shared menu pieces, so a restyle is one edit: `look::section` (section heading), `icons::lead_button` and `lead_pair`
  (buttons with an icon), `widgets::tab_lead` (the plate slides between tabs), `choice_sel` in `options.rs`.
- Pause-family pages (pause, seed, time, season) are tweened and spammable on `Morph`: a change never restarts an open page.
  Keep new pages in that family on `Morph`.
- Every other open, close and slide uses `motion::Tween` on `Menu` (`hub_open`, `hub_slide`, `hearth_ring`) or on the HUD
  (`pack_motion`, `craft_t`, the F3 `reveal`, the mode switcher's `shown`). Step them once a frame with the real `dt`. Do not
  keep an `Instant` for a motion: a capture cannot hold it, and it cannot be reversed mid-move.
- The world ignores play keys and mouse input while a menu is open (`Game::menu_open`).
- Menu text is egui text. The Orvale look's type is Marcellus (names, tags) and Spectral (text), per `plate.rs`. In-game
  text stays egui (decision 2026-11-30, `in-game-text-egui`).
- `terrane_ui` names no game and no game text. Keep it that way; the look lives in `crates/terrane_app/src/menu/`.
- The engine name list: `crates/terrane_app/src/menu/*` still names the game (`KNOWN_BREAKS`).

## Performance mechanisms and toggles

- Glass blur should run only while a glass menu is open, and `Under` should paint its second pass only when something sits
  under the glass (inferred from the module docs; confirm in `glass.rs` and `lib.rs` before relying on it).
- Menus render only when open. Closed menus cost nothing (inferred from the `menu_open` checks; confirm in `menu_frame`).
- `TERRANE_MENU_THEME=glass` selects the glass look; default stone.
- `TERRANE_MORPH_*` and `TERRANE_INTRO_AT` fix the timing of menu morphs and the intro for captures (names only here; read
  `morph.rs` and `title.rs` for units).

## How to test

- `cargo test --release -p terrane_app` (layout and menu unit tests in `menu/`).
- `cargo test --release -p orvale_game` (inferred: the menu and hub modules have tests; check with `grep -rn "#\[test\]"`).
- Look: capture the menu presets (`pause`, `gallery`, `title` and their `+glass` forms; see
  `rendering/capture-and-profiling.md`), and check the morph with `TERRANE_MORPH_AT`.

## Related decisions

- `memory/decisions/2026/2026-11-30-liquid-glass-theme.md` (Temporary): glass is a switchable prototype, stone stays default.
- `memory/decisions/2026/2026-11-30-title-options-screens.md`: one style, custom controls.
- `memory/decisions/2026/2026-11-30-in-game-text-egui.md`: egui 0.31 over the wgpu frame.
- `memory/decisions/2026/2026-12-03-menu-depth.md`: stepped depth in the look.
- `memory/decisions/2026/2026-12-04-menus-to-orvale-game.md`: the menus moved to `crates/orvale_game` (step S2c).
- `memory/decisions/2026/2026-12-04-pack-glass-cutout.md`
- `docs/game/PLATE_STYLE.md`, `docs/game/TOASTS.md`, `docs/game/ORVALE_LOOK.md` (the look; game content)

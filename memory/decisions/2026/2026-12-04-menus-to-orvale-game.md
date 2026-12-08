# The menus move to crates/orvale_game (step S2c)

Status: Decided

**Decided** (4 Dec 2026, coordinator, after the game seam in `2026-12-04-game-seam.md`).

- The game's menus (`mod`, `gallery`, `hub`, `hub_storage`, `morph`, `options`, `pause`, `title`, `versions`) move to
  `crates/orvale_game/src/menu/`. `Builtin` moves with them and implements `terrane_app::game::Game`.
- `terrane_app` keeps `menu::{liquid, look, plate, widgets}`, the drawing that its own UI (hud, toast, chat, switcher)
  shares. These still use `orvale` for the theme, so the `orvale` dependency stays until S4.
- The binary moves to `orvale_game` and keeps its name, `terrane_app`, so `terrane_app.exe`, the launcher's GAME
  constant and the update scripts keep working. Build commands change from `-p terrane_app` to `-p orvale_game`.
- The guard list drops the moved files and `terrane_app/build.rs`. No entries are added.

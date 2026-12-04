# 2026-12-03 G switcher in Options glass

- The G picker is drawn with egui in the HUD frame: a liquid-glass sheet and glass cards (menu::liquid), Marcellus
  title and names, Spectral blurb and hint, a gold ring that glides, and a gold countdown bar.
- Glass panels for the HUD go in `App::hud_panels` and render when the menus are closed.
- Interim toast in the stone style (cut corners, lined border, serif). To be replaced by the chat thread's notify API.
- Edits outside my files, approved through the coordinator: menu/mod.rs (`pub(crate) mod liquid/look`) and
  app/chat_keys.rs (switcher drawn in the chat's egui frame).
- Removed pixel_font.rs (no users left).
- Verified: build, app tests, captures `mode_switcher` and `mode_toast` looked at. Not played live.

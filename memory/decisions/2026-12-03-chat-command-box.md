# Chat and command box: where the pieces live

Status: Decided, 3 Dec 2026 (Nate picked mockup A, "Hearth Log", on 3 Dec 2026)

## Decisions
- The command table, parsing, suggestions and autofill are engine code in `terrane_core::command`. The chat's
  line log, the fade curve and the typed line with its history are in `terrane_core::chat`. Both are plain
  data, no window, and tested by `cargo test`.
- The game's commands (names, arguments, what each does) live in `orvale::commands`. The engine knows no names.
- Drawing is egui in `terrane_app/src/chat.rs`. Keys and command actions are in `terrane_app/src/app/chat_keys.rs`.
- Layout is mockup A: lines stacked above the box on the bottom-left, the box on the bottom edge, the suggestion
  list above the box. T opens an empty line, / opens one with the slash in it, Esc closes, Enter runs.
- While the box is open, lines do not fade and the game gets no movement keys.
- Plain lines (no slash) are shown as the player's own. There is no multiplayer yet, so there are no join messages.
- `/give` is left out until the inventory exists. `/gamemode` calls `App::set_mode` (game modes, PR #111).
- Mode changes from any source (`/gamemode`, the G switcher) reach the chat through `take_mode_events` every
  frame, as `ModeChanged::message` lines.

## Why
- Engine code stays free of game names, and the command table can be tested without a GPU.
- Minecraft-style placement keeps the lines out of the centre of the view.

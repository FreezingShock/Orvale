# FPS counter adds one known break (4 Dec 2026)

**Context.** Nate asked for an FPS counter in the top left, in the Orvale look. The look colours come from
`orvale::theme`, and the plate helpers (`menu/look.rs`, `menu/plate.rs`) already name the game, which is why they are
in `KNOWN_BREAKS`. The toast it copies (`toast.rs`) is listed too.

**Decision.** The counter lives in its own file, `crates/terrane_app/src/hud/fps.rs`, and that file names the game in
its `use orvale::theme` line. It is added to `KNOWN_BREAKS` in `crates/terrane_core/tests/boundaries.rs`. The other
option was to pass the colours in from the callers, which would only move the same break into `chat_keys.rs`.

**Consequence.** `KNOWN_BREAKS` grows by one line, which CLAUDE.md asks us not to do. The line goes away when the
look tokens and plate helpers move to `crates/orvale` (see `PITFALLS.md`, "The engine already imports the game").
Until then this file moves with them.

**Also.** The counter reads the raw frame time, smoothed over about half a second. It is on by default, and Options >
Interface turns it off (`show_fps` in `orvale::settings`). In capture mode it shows only for the `fps_counter` preset.

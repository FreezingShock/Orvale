# Clock, toasts, chat and typed commands (`terrane_core`)

## Purpose

Plain data and rules for four small systems the app draws over the world: the world clock and sun position, the stack of
short notices (toasts), the chat log and its typing state, and the typed-command parser. Each keeps its rules here so
`cargo test` checks them without a window. The app and the game decide how they look.

## Key files and entry points

- `crates/terrane_core/src/sky.rs`:
  - `Calendar`: day length and season length, and `latitude`. `year_days`.
  - `WorldTime`: one number, `days` (whole days since the world began plus the fraction of the day; 0.0 midnight, 0.5 noon).
    Entry points: `at`, `hour`, `advance(cal, seconds, speed)`, `skip_to_hour`, `set_hour`, `set_season_day`, `season`,
    `day_of_season`, `season_weights` (four weights that blend season looks), `declination`, `sun_dir`, `moon_phase`,
    `moon_dir`, `daylight`, `to_text` and `from_text` (the clock's save text).
  - `SEASONS` = 4. `LOW_SUN_POWER` = 2.0 (how fast the light fades at low sun).
- `crates/terrane_core/src/toast.rs`: the notice stack rules. `Stack::push(tag, text, tone, has_detail, now)`, `update`,
  `views` (what to draw this frame), `live`, `visible`. Constants: `MAX_VISIBLE` 3, `MAX_LIVE` 6, `ENTER` 0.22 s,
  `HOLD` 3.0 s, `EXIT` 0.30 s, `EXIT_FAST` 0.12 s, `GLIDE` 14.0. `ease_out` and `ease_in`.
- `crates/terrane_core/src/chat.rs`: `Log` (`push`, `recent`, cap `LOG_CAP` 100), `Typing` (the line being typed with
  history: `open`, `type_text`, `backspace`, `move_selection`, `accept`, `submit`, `history_up`, `history_down`, cap
  `HISTORY_CAP` 50). `alpha(age)` gives a line's fade: `FADE_IN` 0.2 s, `HOLD` 8.0 s, `FADE_OUT` 1.0 s.
- `crates/terrane_core/src/command.rs`: a table of named commands with arguments, `parse`, and the suggestions the box
  shows while typing (`Choice`). Plain text in, plain text out. The game supplies the table.
- `crates/terrane_core/src/coord.rs`: typed coordinates in the Minecraft syntax. A plain number is an absolute position,
  `~` is relative to the player, `^` is relative to the view. `Coord::parse`, `resolve`, `mixes_local`, `tidy`.
- `crates/terrane_core/src/spring.rs`: a damped spring (`step`). Used for things that should lag and settle.

## Data flow

Clock: game calls `WorldTime::advance` each frame with scaled seconds -> the app reads `sun_dir`, `daylight`,
`season_weights` for the sky shader and lights (`crates/terrane_app/src/app/sky.rs`).
Toasts: game pushes a notice -> `Stack::push` -> the app calls `update(now)` each frame and draws `views(now)`.
Chat: keys edit `Typing`; Enter calls `submit`, which returns the line for `command` to parse; the log holds the results.

## Invariants and gotchas

- Time is a single float. Very large day counts lose precision; `WorldTime` stores days, not seconds.
- The clock's text form is part of the save (`WorldTime::to_text`). Changing the text form needs a read test for the old one.
- Toasts: a stack closes up when one leaves, and the oldest leave faster when new ones arrive (module doc). Keep the
  visible limit in one place.
- Chat fade is a pure function of age, so a line's look never depends on the frame rate.
- `coord` resolves against the player's position and view, so the same text can mean different places at different times.

## Performance mechanisms and toggles

- All of this is per-frame arithmetic on a handful of values. No allocation of note except the view lists.
- `spring::step` takes the time step from the caller, so it is frame-rate independent.

## How to test

- `cargo test --release -p terrane_core`: `tests/core.rs` and the unit tests in `sky.rs`, `toast.rs`, `chat.rs`,
  `command.rs`, `coord.rs` (find them with `grep -n "#\[test\]"`).
- Visual checks (toast and chat look) are done in the app; see `rendering/capture-and-profiling.md`.

## Related decisions

- `memory/decisions/2026/2026-12-03-sky-day-night-seasons.md`
- `memory/decisions/2026/2026-12-03-chat-command-box.md`
- `memory/decisions/2026/2026-12-03-coordinate-syntax.md`
- `memory/decisions/2026/2026-12-04-chat-beside-hotbar.md`

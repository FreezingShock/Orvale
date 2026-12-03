# Toasts: short notices in the plate style

A toast is a short notice at the top of the screen: an announcement, a level-up, a milestone, a game mode
change. It says one line. A longer breakdown goes to the chat, and the toast says "details in chat".

Code: `crates/terrane_core/src/toast.rs` (the rules, no graphics), `crates/orvale/src/notice.rs` (the kinds),
`crates/terrane_app/src/app/notify.rs` (the call and the presets), `crates/terrane_app/src/toast.rs` (drawing).
The look is the mode toast from `switcher.rs` (Mode toast, #130), and it is in `PLATE_STYLE.md`.

## Calling it

```rust
use orvale::notice::Kind;

// A short line on screen. With a detail, the detail also goes to the chat as a system line.
self.notify(Kind::LevelUp, "Level 4 reached", Some("Level 4: you have 2 stat points to spend."));
self.notify(Kind::Announcement, "Night is coming to Orvale", None);
```

`App::notify(kind, text, detail)` is `pub(crate)` in `app/notify.rs`. It is marked `#[allow(dead_code)]`
until the character thread makes its first call. Remove that attribute when the first caller lands.

## Kinds

| Kind | Tag on the plate | Tone | Used for |
| --- | --- | --- | --- |
| `Announcement` | ANNOUNCEMENT | Plain (Ember tag and diamond) | Story beats, world news |
| `ModeChange` | GAME MODE | Plain | A game mode set or changed |
| `LevelUp` | LEVEL UP | Gain (Glow tag and diamond) | Level, stat points |
| `Milestone` | MILESTONE | Gain | First cairn, first night survived, and the like |

A new kind means a new row in `orvale::notice` and in this table. Engine code does not name kinds.

## The rules

These are in `terrane_core::toast`, with no graphics or game names:

- At most **3** toasts show at once (`MAX_VISIBLE`). A fourth pushes the oldest out.
- Up to **6** toasts can be alive at once, leaving ones included (`MAX_LIVE`). Past that, the ones already
  fading are dropped at once, oldest first.
- A toast enters in `ENTER` (0.22 s): it fades in and drops 10 points into its slot (ease-out).
- A toast holds for `HOLD` (3.0 s), then leaves in `EXIT` (0.30 s): it fades out and lifts (ease-in).
- When more than 3 show, the oldest leaves in `EXIT_FAST` (0.12 s), so the stack reads as newest-first.
- The stack closes up with a glide (`GLIDE`, an exponential approach, so frame rate does not change its speed).
  Slots are contiguous from the top, so a toast that leaves never leaves a hole.
- The clock is the app's clock. A time that goes backwards or is not finite does nothing.

The core tests check these rules: `at_most_three_are_visible_and_the_newest_stay`,
`a_constant_stream_stays_bounded_for_a_minute`, `a_burst_of_two_hundred_in_one_instant_is_capped`,
`slots_are_contiguous_from_the_top_and_the_stack_closes_up`, and `the_glide_closes_most_of_the_gap_in_half_a_second`.

## Drawing and cost

- Toasts are drawn in the chat's egui pass (`chat_frame`), not in their own. Two `ui.run` calls in one frame
  send font uploads to the wrong pass and panic (`Tried to update a texture that has not been allocated yet`).
- A toast is not drawn while a menu is open, and the stack keeps running on its clock. A notice that
  expires under a menu is gone when the menu closes.
- The ignored bench `toast_draw_cost` in `crates/terrane_app/src/toast.rs` streams a new toast every 0.4 s:
  `cargo test --release -p terrane_app toast_draw_cost -- --ignored --nocapture`. Headless, the draw is about
  0.007 ms of CPU a frame and tessellation about 0.006 ms, against a 16 ms budget.

## Captures

- `toast_stack`: four notices in a row, with the oldest leaving as the newest arrives.
- `toast_burst`: twelve at once, so the cap of three shows.
- `mode_toast`: the reference mode toast from `switcher.rs`, to compare the spacing against.

Run: `TERRANE_CAPTURE=preset:mode_toast,toast_stack,toast_burst xvfb-run -a -s "-screen 0 1280x800x24" ./target/release/terrane_app`.
Output goes to `./captures/`.

## Not yet

- The G switcher still draws its own mode toast (`Force::Toast` in `switcher.rs`). A real mode change will
  show two toasts in the same spot if the character thread also calls `notify` with `ModeChange`. Move the
  switcher's toast onto this stack, or make the mode change call only one of them.
- Nothing calls `notify` in the game yet. The character thread is the first caller.

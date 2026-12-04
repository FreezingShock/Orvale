# 2026-12-04: launcher is resizable, with a 960 by 640 minimum

Thread: "Make the launcher resizable" (Nathan asked for a resizable launcher that works at many sizes, with a
reasonably big minimum).

## Made
- `crates/orvale_launcher/src/main.rs`: the window is resizable (`with_resizable(true)`), and its minimum is
  `MIN_WIDTH` 960 by `MIN_HEIGHT` 640 (`with_min_inner_size`). It still opens at 960 by 700.
- The minimum height is 640, not the 600 in the brief. The how-to card has nine rows, and at 600 points it cannot
  fit beside the latest-update card even with tighter spacing. Below `TIGHT_BELOW` (700 points) the left column
  uses tighter gaps, a 20-point key chip and 14-point action text. At 700 and above it keeps the old spacing.
- The left column sits in a vertical `ScrollArea`. At every size up to the minimum it fits without scrolling. The
  scroll area is a safety net, so a longer commit title or a future change scrolls instead of running off the window.
- `resize_grips`: the window is borderless, so it has no system resize border. Eight thin grips (6 points along each
  edge, 14 points square at each corner) set the matching resize cursor on hover and send
  `ViewportCommand::BeginResize` on drag. They are drawn last, so they sit over the sheets and the top strip's drag
  area. The top strip's drag and its two window buttons do not overlap the grips.
- The `ui.interact` ids are stable (`Id::unique` hashes its source), so drag detection works across frames.
- Nothing in `build.rs`, the `.bat` or `.vbs` files, `process.rs` or the launch and update code changed.

## Verified
- `cargo fmt --all -- --check`: clean.
- `cargo test -p terrane_core --test boundaries`: passes.
- `cargo build -p orvale_launcher` (debug, Linux): builds without warnings. `cargo clippy -p orvale_launcher`: no
  warnings from the launcher crate.
- Captures on a virtual X display (Xvfb, Mesa software GL, no window manager), with each window size set by
  `xdotool windowsize`. Seen: 960 by 640 (minimum, all nine how-to rows visible, about 20 points of slack),
  1920 by 1080, 2560 by 1080 ultrawide (column left, slideshow fills the rest, Update bottom right), 1000 by 1400
  tall (column at top, dark band below), and the Settings sheet at 960 by 640 (the sheet's own scroll area holds
  the lower settings). At 1280 by 720 and 960 by 700 the captures exist but were not looked at in this session.
- Before this change, 960 by 600 cut off the how-to card (rows "1/2" through "Esc" were gone).

## Not verified
- Not run on Windows or macOS, and not seen on the PC's GPU. CI checks that it compiles, not that it looks right.
- The resize grips were not exercised by a real drag. Xvfb has no window manager, so the sizes were set with
  xdotool. Whether `BeginResize` works on each platform's borderless window is unknown: X11 and Windows should
  work; macOS may not support `drag_resize_window` in this winit version (it may fall back to the native edge
  resize, or do nothing). Check on the PC and on the Mac.
- Ultrawide: the screenshots are 880 by 600 source images, so at 2560 wide they are magnified about 2.9 times and
  look soft. This is a source-asset limit, not a layout bug. Larger captures would be a separate task.
- Window size is not remembered between launches (eframe persistence is not enabled in this crate).

## Next
- Nathan to resize the launcher on the PC (Windows) and the Mac, grab each edge and corner, and say whether the
  minimum of 960 by 640 is right.
- Decide whether the ultrawide art needs larger captures.

## Later in the same PR: "Your worlds" replaces the How to Play card
Nathan commented on the 960 by 640 capture ("find something else to put here"). The coordinator asked for a
"Your worlds" panel in place of the how-to card.

### Made
- `crates/orvale_launcher/src/worlds.rs` (new): reads `saves/seed_<n>/` from the launcher's working folder, the same
  folder the game uses, since `play()` starts the game without changing it. Each world's clock comes from its
  `time.txt`. "Last played" comes from that file's modified time, shown as "7 min ago" and "2 days ago".
- `crates/orvale/src/seasons.rs`: `saved_reading` turns the text of `time.txt` into the chat reading ("Autumn,
  Day 13, 4:48 PM"). It has a test.
- `crates/orvale_launcher/src/main.rs`:
  - "Your worlds" card: the newest worlds, with their seed, last played time and clock. The card shows as many
    rows as the column has room for, and counts the rest in its heading ("2 more"). With no saves it shows an
    empty-state line.
  - CONTINUE starts the newest world by passing its seed as the game's first argument. It is locked while an update
    is behind, the same as Play.
  - The How to play card became a button under the worlds card. It opens a How to play side sheet with the same
    nine rows.
  - The saves are re-read every 10 seconds.
  - `play()` takes an optional seed. Play passes none, so Play behaves as before. This is a small change in the
    launch code, limited to the seed argument.

### Decisions
- Worlds have no names yet, so each is shown by its seed. A name would need a save field the game does not write.
- The worlds are not clickable. Only the newest has a Continue button, as asked.
- "Recent changes" was not used, because the saves could be read cleanly.

### Verified
- `cargo fmt --check`, `cargo clippy -p orvale_launcher -p orvale` (no warnings in the changed files),
  `cargo test -p terrane_core --test boundaries`, `cargo test -p orvale`.
- Captures under Xvfb with sample saves (seeds 7, 2026, 31415 and an empty 99 folder): 960 by 640 (two worlds,
  "2 more", Continue, How to play), 1280 by 720, 1920 by 1080, 2560 by 1080, 1000 by 1400, the How to play sheet,
  and the empty state.
- The sandbox was behind origin, which locks Continue. The enabled state was captured with update checks off.

### Not verified
- Continue has not been clicked in a running game. The seed argument matches what `terrane_app` reads (the first
  argument).
- The saves folder on the PC and the Mac is not checked. It depends on the working folder the shortcut sets.

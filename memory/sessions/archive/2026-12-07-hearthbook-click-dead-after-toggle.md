# Session: Hearthbook clicks dead after rapid open and close (7 Dec 2026)

## Made
- Found the cause: the Pack's book swap (`hud::book_t`) steps by at most 1/30 s per frame. At a low frame rate the swap runs for
  seconds, and `live_book` (swap >= 0.999) keeps the book's clicks off until it lands. The fade of the book is on the same progress,
  so the book looks greyed meanwhile.
- Fix: the swap lands once its wall-clock time passes `pack::BOOK_SWAP_MAX_SECS` (0.7 s). Hud gets `book_since`, set each time
  the swap is asked for.
- Repro script: `docs/workflow/input-scripts/hearthbook_rapid_toggle.input`.

## Verified (and how)
- Headless (xvfb, software renderer, fps 3 to 9): before the fix clicks failed at 1.2 s after six rapid M, E, M presses; after the fix
  they open Quests at 1.2 s, 1.8 s and 2.4 s. The debug trace before the fix showed `book_t` still moving (progress 0.87) at the click,
  with `live_book=false`.
- `cargo fmt --all -- --check`: clean. `cargo test --release -p terrane_app hud`: 81 pass. `cargo test --release -p terrane_core`: 180 pass.

## Not verified
- Nate's PC at 60 fps: the swap lands in 0.42 s there, so the bug shows only at low frame rates. Needs a look on the PC.
- The first PC run showed M opening Pause. Not explained; M is bound to the Hearthbook only, and the shots were not viewable afterwards.

## Next
- PC check of the rapid toggle script after merge.

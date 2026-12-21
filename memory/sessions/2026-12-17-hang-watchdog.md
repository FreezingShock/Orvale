# 2026-12-17 Hang watchdog (thread "Find and fix the game freeze")

## Made
- `terrane_app::watchdog`: a thread checks a heartbeat the main thread keeps (frame start, each frame span, each window event, named waits). Stuck for 5 s (`TERRANE_HANG_SECS`) in a frame or event handler: appends one line to `hang_log.txt` in the settings folder (`%APPDATA%\Orvale`) with the frame number, last finished frame span, blocking wait name (quit join or save reply), startup marks and thread count. One line per stall; file capped at 64 KB. Engine side is generic; the game passes the path in `orvale_game/src/main.rs`.
- Read-through of 7eec952..f86b8b3 (preload #1524, light #1551, village, candles): no unbounded loop on the main thread. Light flood is bucketed and runs on mesh workers.

## Verified
- Unit test `a_stalled_frame_is_reported_once` passes; `orvale_game` builds; boundary guard run.

## Not verified
- The cause of the 17 Dec 8:40 hang is NOT found. Leading suspect (unproven): the main thread joins the world thread on quit (and `retired` worlds), and the world thread saves first; with the preload backlog that may exceed Windows' 5 s limit. Nothing run on a GPU or the PC.

## Next
- Nate plays on the new build; if it hangs again read `hang_log.txt`. If it names the quit join, make the exit wait non-blocking (hide window, then join).

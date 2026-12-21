# 2026-12-18 launcher updater vs bad networks

## Made
- git network calls (check and pull) now die on a hard deadline (25 s check, 120 s pull) and on git's own low-speed cutoff (under 1 KB/s for 15 s), and the child is killed instead of left running behind the window.
- Pull retries up to 4 times with 2/4/8 s waits on network-looking errors only (`update::is_network_error`); other errors stop at once. Retry shown as a line under the bar.
- Bug fixed: a failed DOWNLOAD used to write the build-failed marker for the current HEAD, which could lock Play on a good game. Only a failed build locks Play now.
- Stale git lock files (index.lock etc. older than 10 min, left by a launcher closed mid-pull) are cleared before an update.
- Offline and failure text is one plain line ("the connection dropped. Check your Wi-Fi or VPN...").

## Verified (how)
- cargo test: orvale_shell update (16 ok); orvale_launcher network_tests (3 ok) with real git against a silent TCP server (cut at deadline), a refused port, and old/fresh lock handling. Linux only.

## Not verified
- Real Wi-Fi drop, VPN toggle, a release landing mid-download, and kill -9 mid-update on PC/Mac. Windows/Mac not built here (CI will).
- Not changed: the Mac stale launcher.building marker (20 min after kill -9); the cargo build stage is not network-bound.

## Next
- PC/Mac run: toggle Wi-Fi during Update, confirm retry lines and that Play stays unlocked.
- Consider resumable build marker if kill mid-build proves common.

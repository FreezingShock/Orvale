# Launcher redesign (session)

**Changed**
- `crates/orvale_launcher/src/main.rs`: rewritten. Borderless window with a drag strip, round Play/Update
  button, progress ring, confirmation, latest update card, slide-out Settings and Updates sheets with Escape
  and backdrop to close.
- `crates/orvale_launcher/src/ui.rs`: drawn widgets (cairn, round button, progress ring, confirmation, gear,
  cross, bar, icon button). `icon_button` now takes a rect.
- `crates/orvale_launcher/src/process.rs`, `crates/orvale/src/{history,update}.rs`: from earlier in this branch.
- Merged origin/main (9 commits) with no conflicts.

**Verified**
- `cargo build --release -p terrane_app -p orvale_launcher --locked`: clean, no warnings.
- `cargo test --release -p terrane_core -p orvale --locked`: passing.
- `cargo fmt --all -- --check`: clean.
- Xvfb screenshots: main screen in the Behind state (Update, latest card), Settings sheet, Updates sheet
  opening and scrolling the cached feed. Backdrop click closes the Settings sheet.

**Not verified**
- Lazy loading of the second page of the feed: scrolling works, but I did not confirm a page 2 load visually.
- Escape key closes a sheet: the Xvfb key event did not reach the window, so this is untested.
- The Windows path: Orvale.vbs start, CREATE_NO_WINDOW, the wscript relaunch, and the Update flow. These
  still need the PC thread to test.
- Stale cargo fingerprint: one `terrane_app` build failed with "spawn_view not found" until `village.rs` was
  touched. The source was correct. Worth remembering if it shows up again.

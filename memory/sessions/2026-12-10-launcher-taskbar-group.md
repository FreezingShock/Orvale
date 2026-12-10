# Launcher taskbar grouping (10 Dec 2026)

## Made
- Cause: the Orvale shortcut targets wscript.exe (Orvale.vbs -> update_and_run.bat -> launcher). The running launcher
  had no AppUserModelID, so Windows grouped it as its own app and showed a second icon beside the pin.
- `orvale_core::taskbar::set_app_id()` sets AppUserModelID `Orvale.Orvale` (Windows only, no-op elsewhere). Called
  first in the launcher and game `main`.
- `tools/make_shortcut.ps1` writes the same ID into both .lnk files (Orvale.lnk next to the VBS, and the desktop one)
  through IPropertyStore, so a pin of that shortcut groups with the running launcher and game.

## Verified
- `cargo check -p orvale_core -p orvale_launcher -p orvale_game` on Linux: passes.
- `cargo check -p orvale_core --target x86_64-pc-windows-gnu`: passes (the cfg(windows) code compiles).

## Not verified
- Taskbar behaviour on Windows. Needs Nate's PC: re-run make_shortcut.ps1 (or update_and_run.bat), unpin the old
  icon, pin the new Orvale.lnk, launch, and check the icon groups.
- The PowerShell IPropertyStore snippet has not run on Windows PowerShell 5.1.
- macOS Dock grouping: not changed.

## Next
- Nate: unpin the old Orvale icon, then pin the refreshed shortcut (Desktop\Orvale.lnk or the one in the Orvale folder).
- If the pin still splits, check the AUMID in the .lnk with a property dump and check that the launcher window uses
  the same ID.

# Session: launcher no longer fails when the exe is running

## Made
- `scripts/update_and_run.bat`: before cargo builds, the running `orvale_launcher.exe` and `terrane_app.exe` are renamed to `*.old.exe`. Windows lets a running exe be renamed but not overwritten or deleted, so cargo can now write new copies under the usual names. The `*.old.exe` copies are deleted at the next update.
- If the build fails and an older exe exists, the old copies are moved back and that version is started. The script exits with code 3, and says so in the console and in `build_log.txt`.
- `Orvale.vbs`: exit code 3 shows an information box ("Orvale started the previous version, because the new build failed"). Any other non-zero code still shows the "did not start" box.

## Cause of the "Orvale did not start" dialog
- `build_log.txt` (Dec 3, 18:46 PC time) ends with `failed to remove file target\release\orvale_launcher.exe: Access is denied`.
- Cargo removes the old exe before writing a new one. A running exe cannot be removed, so the build exits with an error, the script exits with code 1, and `Orvale.vbs` shows the dialog.
- The launcher can be open while the update runs. After an update, it starts `Orvale.vbs` again and closes after about 3 seconds. The game's `terrane_app.exe` can also be running. Either one can hold a lock.
- New commits land on main several times a day, so the rebuild runs often.

## Verified
- Stand-in `git` and `cargo` in a throwaway folder (`C:\dev\relock-test`), with a running copy of an exe in `target\release`:
  - Original script: exit 1 with "Access is denied". This reproduces the dialog.
  - New script, build succeeds while the old exes run: exit 0, stamp written, old copies parked.
  - New script, build fails while the old exes run: exit 3, old copies restored and started.
  - New script, build fails with no old exes: exit 1, as before.
  - New script, first build with no old exes: exit 0.
- A running exe can be renamed and its name reused on this PC. Deleting the renamed copy while it runs is refused.

## Not verified
- The real update path on the PC: the game and launcher were not stopped or started, and the VBS message box was not shown.
- The message box in `Orvale.vbs` for exit code 3 has not been seen on screen.

## Not changed
- The `ORVALE_RELAUNCH` three-second wait is kept.
- The skip-build stamp logic is unchanged.

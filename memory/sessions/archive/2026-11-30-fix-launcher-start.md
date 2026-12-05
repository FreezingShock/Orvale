# 2026-11-30: Orvale.vbs could not find the launcher exe (thread `claude/project-thread-hwxz1w`)

## Made
- Nathan's PC showed "Windows cannot find 'target\release\orvale_launcher.exe'" after double-clicking `Orvale.vbs`. That dialog comes from the `start` line in `scripts/update_and_run.bat`, so the build step reported success but left no exe at that relative path.
- `scripts/update_and_run.bat` now pins `CARGO_TARGET_DIR` to the Orvale folder's `target`, so a machine-wide cargo setting cannot move the output. It uses an absolute path to the launcher, checks the exe exists after the build, and on a miss writes the target dir and the expected path into `build_log.txt`.
- `Orvale.vbs` now points to `build_log.txt` in its message.

## Verified
- Read through by hand. This container runs Linux, so the batch file was not run. CI's `app-windows` job already builds `orvale_launcher` for Windows on this code, so compile is not the cause.

## Not verified
- Not run on the PC. The PC thread needs to double-click `Orvale.vbs` and report the result, or `scripts/update_and_run.bat` if it fails.
- If the cause is a `build.target` in a user cargo config, the exe lands under a triple folder. The new check would catch that and log it, but would not fix it.
- The failure message is the system message box, not the Farcairn theme. A themed failure view belongs to the launcher's update flow.

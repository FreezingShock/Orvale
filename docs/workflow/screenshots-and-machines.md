# Screenshots and machines (detail for WORKFLOW sections 3 and 7)

Read this when your change is visual, or when you work on the PC or the Mac. The steps are in `docs/WORKFLOW.md`.

## 3. Screenshots: visual changes

- Every PR that changes how the game looks adds a capture preset for that look: a name in `presets()` in
  `crates/terrane_app/src/capture.rs`, with its position, yaw and pitch. Run the presets and look at the PNGs yourself
  before merge. Say in the PR what you saw.
- Capture mode draws the poses to PNG and exits. It hides the window and sends no keys, so it never takes focus from
  Nathan. Never send keystrokes or clicks to Nathan's PC.
- **Focus-safe rule (6 Dec).** A capture on any machine must not steal focus, move the cursor or change the display.
  The capture window is created hidden and inactive (`with_visible(false)`, `with_active(false)`), never fullscreen
  (the saved fullscreen setting is ignored), and capture never grabs, confines, warps or hides the cursor (`App::grab`
  returns early). Do not add `set_fullscreen`, `focus_window`, window levels or cursor calls to the capture path.
- **One PC run at a time, batched.** Put every preset for a batch in one `TERRANE_CAPTURE=preset:a,b,c` launch, not one
  launch per shot. Each launch opens a window and loads the world, so relaunching is the slow part. Build once per commit.
  ```powershell
  $env:TERRANE_CAPTURE = 'preset:spawn,ring_water,far_view,shadow_close'
  .\target\release\terrane_app.exe 7
  ```
  Pictures go to `captures/`. `docs/REFERENCE.md` lists every preset, variable and script line.
- Headless captures run on a software renderer (Mesa lavapipe under Xvfb on Linux). They miss GPU-only bugs. The LOD
  crossfade (#142) broke the plaza views only on the PC and was reverted in #145. So a render change also needs the PC's
  capture run after merge, and the PR must say so.
- For timing, use `TERRANE_CAPTURE_HOLD` with `TERRANE_FRAME_LOG_SETTLED=1`, so the numbers start after loading. Compare
  captures against a baseline built from the same commit. An old binary once made a ribbon look new.
- **Automatic check.** After each merge, the PC runs every preset and diffs it against the accepted set (scripts/gpu_check.ps1, see docs/workflow/gpu-check.md). It does not replace the look check above; it catches a change the diff shows, and it needs Nathan to accept new pictures.
- Small tooltip or Hearthbook-page tweaks: use a preset batch, not a script (about 45 s for any number of shots vs 95 s). See `docs/workflow/tooltip-iteration.md`.
- To check a click, a key or a hover (not just how a frame looks), use scripted input (`TERRANE_INPUT`). It runs the same headless way and writes PNGs and a PASS or FAIL report. See `docs/workflow/scripted-input.md`.
- Post the screenshots in the hand-back message (six at most per post), so Nathan sees them without digging.

## 7. Machines and worktrees

| Machine | Folder | Rule |
| --- | --- | --- |
| Windows PC: i7-13700, RTX 3060 Ti, 16 GB | `C:\dev\Orvale` | The capture station's checkout. It stays on `main`. Run `scripts/update_and_run.bat` only here |
| Windows PC, a thread's work | `C:\dev\orvale-<slug>` | A worktree: `git worktree add C:\dev\orvale-<slug> -b <branch> origin/main`. Never switch the branch of `C:\dev\Orvale` |
| MacBook Air | `/Users/natea/Projects/Orvale` | Must also build. Use `scripts/update_and_run.sh` (or `Orvale.command`) |

`scripts/update_and_run.bat` runs `git switch main` in whatever folder it is in, so do not run it inside a worktree. It skips the
build only when its build stamp equals `HEAD` and the launcher exe exists. `scripts/update_and_run.sh` has no stamp and always builds.

Threads cannot send keystrokes to the PC. Verification there is capture mode, or Nathan running the game.


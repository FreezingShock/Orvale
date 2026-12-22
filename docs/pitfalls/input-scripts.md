# Scripted input

Read when you write or fix a `TERRANE_INPUT` script. Rules for every change are in `CLAUDE.md`.

## How to work here

- A key or click change gets a script in `docs/workflow/input-scripts/`. Syntax: `docs/workflow/scripted-input.md`.
- Copy a working script's pose and setup, wait in frames, and end with `expect` lines.

## Pitfalls

- **A script with no checks passes silently.** The GPU check read only the exit code; three creative scripts had stale
  coordinates. End every script with `expect` lines; the GPU check now fails a report with no PASS or FAIL line.
- **Clicks need the layout at the run's window size.** A keybind check clicked y 601 at 1280x720, which was the search box
  below the fold, and typed the binds into it. Scroll to the row, measure it in a shot, click the middle of the button.
- **Scripted `click` is lost on a slow frame.** egui ignores a press held over 0.8 s, and a lavapipe frame takes about that.
  Use `mouse move`, `wait 3`, `mouse down left`, `mouse up left`.
- **Lavapipe drops clicks.** Click scripts failed at 1 to 7 fps headless and passed alone and on the PC (10 Dec). A
  headless click FAIL is unproven until it reruns alone; then ask for a PC run.
- **Coordinates go stale.** Scripts standing at fixed spots broke when spawn and trees moved (`farming_till`,
  `pick_block`). Measure the spawn and the aimed block from the log line first.
- **Work out expected counts from the actions.** A script expected 8 items after two placements and a break; 7 was right.
  Write the sum in a comment.
- **A flight may cross no biome.** A 40 s flight stayed in one biome, so the shots proved nothing. Use `stand` to cross,
  and check the log for the biome before trusting a shot.
- **Hover-only states can be reached.** The Hearthbook attribute card shows only on hover; `profile_skill_tip.input`
  reaches it. Look in `docs/workflow/input-scripts/` before saying a state cannot be seen.
- **A scripted run kept the placed block from the last run.** The anvil placed in one input run was still in the world in the next (saves/ lives in the run's folder), so a script that expected to place it opened its menu on the first click (12 Dec). Instead: Delete the saves/ folder next to the run before a placement script, and put an expect aimed after the placement.
- **Creature time is capped per frame in headless runs.** At lavapipe's 1 to 2 fps, creatures get at most 0.25 s (6 ticks) a frame and a held W key moves the player under a block, so wait_ms and walking under-run (#1065, #1070). Instead: In creature scripts, wait in frames (wait 20 is about 5 s of creature time) and /tp instead of walking.
- **Input scripts click hard-coded pixels, and UI work moves them.** On 12 Dec 8 scripts failed on the PC checks with no game bug: the Hearthbook hub gained and lost tiles (Workbench 640,255 to 677,258; Talismans 565 to 603), the Pack's tab row gained a tab (Recipe Book button 866 to 755), the Recipe Book list reordered (Crafting Table before Plank, Iron Ingot to row 2), and a lab script lacked its '# env: TERRANE_*_LAB=1' line so the lab never existed (feet fell to y 144). Instead: A PR that moves a tile, tab or list slot reruns the scripts that click it (grep the old coordinates in docs/workflow/input-scripts). Give every lab script its '# env:' header. Keep a spawn-relative spot (sea column, map click) out of scripts, or rerun waterfind after a spawn change.
- **Time an animation script in frames, on the fixed clock.** Shots of a 0.5 s flight missed it on a software GPU: at 1 fps a thrown item was picked up before the next check (#1830). Instead: Run with TERRANE_FIXED_CLOCK=1, wait in frames, and read times through clock_at, not started.elapsed().
- **Fixed coordinates in a script break when the terrain changes.** New trees put a maple, and seed 7 a pond, where the portal scripts stood, so the walk-in missed (21 Dec). Instead: start at the spawn point, `conjure 3`, wait in frames, then walk in with KeyW (the crossing test is swept, so 1 fps cannot step over the gate); see `portal_home.input`.
- **A script that waits on time misses on some machine.** The portal film first beat the loading (55 frames on a fast PC), then outlasted the portal's 10 s (slow shots), so both runs filmed no crossing (21 Dec). Instead: wait on state: `conjure 3 keep`, `wait_far_side`, hold KeyW, `wait_dimension`. `wait_near` never ends when the ground was already loaded; use `wait_settled` there.
- **Timed shots drift.** On the PC GPU each script shot stalls the game about 210 ms, so later timed shots of a popup miss its closing (21 Dec). Instead: One shot per popup, or raise a fresh popup for each closing shot.
- **A covered toast waits.** Toasts raised under a menu, the Pack or an unlock card used to expire unseen; a sample player's Hearth Level card can still hide them in scripts. Instead: The stack's wait() holds them; in scripts, wait about 20 s after start before raising popups.
- **Captures freeze the animation clock.** A preset put a card up and expected it to fold away; with the clock frozen the 0.2 s never passed, so the shot showed the old overlap (#1849). Instead: Pose the end state in the preset (queue it, or back-date its start), and test transitions in a core test.
- **`click` can hover a title button without pressing it on a slow renderer.** At 1 fps the press is held over 0.8 s and egui drops it, so a script films the title for minutes. Instead: `mouse move`, `wait 2`, then `mouse down left` and `mouse up left` with no wait between (seen on lavapipe, 21 Dec).
- **A steep scripted camera sees only sky.** A PC script used a guessed pitch and every shot was empty. Instead: Copy the pose from a script that already frames a block, and check the first shot before reading the rest.
- **Scripted flights need frame waits on lavapipe.** The HUD drag spring caps dt at 1/30 s, and lavapipe draws 1-2 fps, so wait_ms 2500 left a talisman ghost mid-flight and its target slot looked empty (talisman_pouch.input, 11 Dec). Instead: Wait in frames (wait 45) before checking or shooting a landed drag; hold ShiftLeft a few frames past mouse up for a shift-click.
- **Headless frame waits drift on slow boxes.** Headless runs cost about 0.8 s a frame on this box, so a wait of N frames is not a fixed time. Keybinds and creative checks failed some steps at different points in two runs (9 Dec). Instead: After opening a menu, use wait_ms (wall clock), not wait N. Compare a failing run against clean main before blaming the branch.
- **Headless keybinds check hangs.** docs/workflow/input-scripts/keybinds_rebind_check.input stops after forward_unbound on origin/main too (9 Dec), with no report, until the timeout. Not caused by a feature branch. Instead: Do not read a hang as a PR failure. Check the same script on main first, then tell the owner of the script. The script has no quit line, so add quit to a temp copy when you need a report.
- **Scripted scroll must reach egui.** Act::Scroll only called on_scroll, which returns early while a menu is open, so wheel scrolling in menus could not be scripted or seen in captures. Instead: Use the script's scroll step (now injects egui::Event::MouseWheel via Ui::inject_wheel) and capture after it.

- **Opening a villager's trades.** face_crowd 4.5 job picked the elder, who sells nothing, and a flower took the click. Instead: Use face_crowd 2.8 grower, skip the talk with ShiftLeft, then Digit2: see trade_menu.input.

- **Aim lags after placing a block.** expect aimed failed with wait 8 on a slow box, though the block was there. Instead: Use wait 24 between placing a block and expect aimed.

- **Toast shots need about 1 s.** A shot 2 frames after Play caught the toast still fading in, as blank panels (PC, PR 1885 check). Instead: Wait about 1 s (wait_ms 1000) before shooting a toast.

- **PowerShell 5.1 stops on native stderr.** With ErrorActionPreference=Stop, a PC check script died on the game's first stderr line. Instead: Set it to Continue around the game and cargo runs, and check LASTEXITCODE.

- **A script quit used to skip the save.** A relaunch check passed headless only because the 30 s autosave ran; on the PC the step was lost. Instead: Quit now saves as closing does. A short relaunch check proves nothing if autosave could cover it.

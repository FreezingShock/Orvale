# Scripted input

Read when you write or fix a `TERRANE_INPUT` script. Rules for every change are in `CLAUDE.md`.

## How to work here

- A key or click change gets a script in `docs/workflow/input-scripts/`. Syntax: `docs/workflow/scripted-input.md`.
- Copy a working script's pose and setup, wait in frames, and end with `expect` lines.

## Pitfalls

- **A script with no checks passes silently.** End every script with `expect` lines; the PC check fails a report with none.
- **A click needs separate steps.** egui drops a press held over 0.8 s, about one lavapipe frame. Use `mouse move`, `wait 3`, `mouse down left`, `mouse up left`. A headless click FAIL is unproven until it reruns alone; then ask for a PC run.
- **Coordinates go stale.** Terrain, spawn and UI moves broke fixed spots and pixels. Start from spawn, measure from the log line or a shot at the run's window size, and a PR that moves a tile or slot reruns the scripts that click it. Lab scripts need their `# env:` line.
- **Wait on state, not on time.** Fixed waits missed on both fast and slow machines. Use `wait_settled`, `wait_far_side`, `wait_dimension` (`wait_near` never ends on loaded ground). Otherwise wait frames for game time and `wait_ms` for wall-clock things (toasts need 1 s, about 20 s after start under a level card).
- **Slow frames change what happens.** At 1 to 2 fps creatures get 0.25 s a frame and walking under-runs: use `/tp` or `stand`, wait frames (20 is about 5 s), use `TERRANE_FIXED_CLOCK=1` for animations, hold Shift past mouse up, and give `expect aimed` 24 frames after placing.
- **Shots disturb timing.** A PC shot stalls about 210 ms, and captures freeze the animation clock. Take one shot per popup, pose end states in presets, and test transitions in core tests.
- **The last run is still in the world.** Delete the run's `saves/` before a placement script.
- **A shot can prove nothing.** A guessed pitch saw only sky and a 40 s flight crossed no biome. Copy a working pose, check the first shot, check the log before trusting it.
- **Show expected counts.** Write the sum behind an expected count in a comment.
- **Before calling a state unreachable or a script broken.** Hover cards can be scripted (`profile_skill_tip.input`), wheel scroll works with the scroll step, and a hang or failure should be rerun on clean main before blaming the branch.
- **Opening a villager's trades.** Use `face_crowd 2.8 grower`, skip the talk with ShiftLeft, then Digit2 (`trade_menu.input`); the elder sells nothing.
- **PowerShell 5.1 stops on native stderr.** Set `ErrorActionPreference=Continue` around game and cargo runs and check `LASTEXITCODE`.
- **A walk can leave a floating lab.** plate_walk held forward 9 s; on the PC that walked off the lab floor, fell 120 blocks and was knocked out. Instead: Put a stop wall in the lab and end with expect health 100 100.
- **Time game rules in game time.** A 1.5 s wait_ms after a fish bite was still inside a 1.1 s window on llvmpipe. Instead: Use wait_game; wait_ms is wall-clock.
- **A tp into a hill lands at spawn.** Creature sections ran in the village after /tp 10 66 130, and a click while still falling was an air slam. Instead: stand on ground a section has already used, and wait before clicking.
